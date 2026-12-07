//! Async command queue bridging the composed `midi_mcp` MCP server to the live `macrocosm` GPUI window.
//!
//! MCP tools call `ui_push("turn\t16\t90")` (tab-separated fields); the GPUI window long-polls
//! `ui_watch(since)` over `r2r`'s `connect :macrocosm, to: :midi_mcp, over: :mcp`, dispatches each
//! command straight to Macrocosm's own actions (updating knobs on screen + sending MIDI), and re-arms.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tokio::sync::Notify;

struct Queue {
    gen: i64,
    events: Vec<(i64, String)>,
}

struct Bridge {
    state: Mutex<Queue>,
    notify: Notify,
}

static BRIDGE: OnceLock<Bridge> = OnceLock::new();

fn bridge() -> &'static Bridge {
    BRIDGE.get_or_init(|| Bridge {
        state: Mutex::new(Queue {
            gen: 0,
            events: Vec::new(),
        }),
        notify: Notify::new(),
    })
}

/// Enqueue one or more newline-separated UI commands and wake any waiting `ui_watch` call.
pub fn ui_push(commands: &str) -> String {
    let b = bridge();
    let mut g = b.state.lock().unwrap_or_else(|p| p.into_inner());
    let mut pushed = 0usize;
    for raw in commands.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        g.gen += 1;
        let gen = g.gen;
        g.events.push((gen, line.to_string()));
        pushed += 1;
    }
    if g.events.len() > 256 {
        let drop_n = g.events.len() - 256;
        g.events.drain(0..drop_n);
    }
    let gen = g.gen;
    drop(g);
    if pushed > 0 {
        b.notify.notify_waiters();
    }
    format!("queued {pushed} UI command(s) (gen={gen})")
}

/// Long-poll for UI commands newer than `since`.
/// - If `since < 0`, immediately returns the current generation so the window catches up cleanly.
/// - Otherwise waits up to 15 seconds until new commands arrive, returning:
///   `<latest_gen>\n<cmd_1>\n<cmd_2>...` (or just `<latest_gen>` on timeout).
pub async fn ui_watch(since: i64) -> String {
    let b = bridge();
    if since < 0 {
        let g = b.state.lock().unwrap_or_else(|p| p.into_inner());
        return g.gen.to_string();
    }

    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    loop {
        let notified = b.notify.notified();
        {
            let g = b.state.lock().unwrap_or_else(|p| p.into_inner());
            if g.gen > since {
                let mut out = g.gen.to_string();
                for (eg, line) in &g.events {
                    if *eg > since {
                        out.push('\n');
                        out.push_str(line);
                    }
                }
                return out;
            }
        }
        let now = tokio::time::Instant::now();
        if now >= deadline {
            let g = b.state.lock().unwrap_or_else(|p| p.into_inner());
            return g.gen.to_string();
        }
        let _ = tokio::time::timeout(deadline - now, notified).await;
    }
}
