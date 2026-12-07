// For scripts/mac-loop.sh: finds an app's window and drives the mouse inside it.
//   mac-window <app> id                   the window's number, for screencapture -l
//   mac-window <app> click X Y            X Y in the window shot's pixels, from its top-left (title bar included)
//   mac-window <app> drag X1 Y1 X2 Y2
//   mac-window <app> key COMBO            a key press: modifiers then a key, joined by -, as cmd-shift-e, alt-left, enter
// Clicking needs Accessibility for the terminal (System Settings > Privacy & Security).
import AppKit

let a = CommandLine.arguments
func fail(_ s: String) -> Never { FileHandle.standardError.write((s + "\n").data(using: .utf8)!); exit(1) }
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
guard let w = list.first(where: {
  ($0[kCGWindowOwnerName as String] as? String) == a[1] && ($0[kCGWindowLayer as String] as? Int) == 0
}) else { fail("no window owned by \(a[1]) on screen") }
let bounds = CGRect(dictionaryRepresentation: w[kCGWindowBounds as String] as! CFDictionary)!
let scale = NSScreen.main?.backingScaleFactor ?? 2

func at(_ x: String, _ y: String) -> CGPoint {
  CGPoint(x: bounds.minX + Double(x)! / scale, y: bounds.minY + Double(y)! / scale)
}
// Posts a mouse event as a single click (click state 1), as a real button does: gpui's on_click ignores a press with
// no click count. A press is held 80ms.
func post(_ type: CGEventType, _ p: CGPoint) {
  let e = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: p, mouseButton: .left)!
  e.setIntegerValueField(.mouseEventClickState, value: 1)
  e.post(tap: .cghidEventTap)
  usleep(80_000)
}
// Raises the app and its window through Accessibility: a background tool cannot make another app active with
// NSRunningApplication.activate on recent macOS, so the click would land on whatever window is on top.
func front() {
  guard AXIsProcessTrusted() else { fail("the terminal needs Accessibility (System Settings > Privacy & Security)") }
  let app = AXUIElementCreateApplication(w[kCGWindowOwnerPID as String] as! pid_t)
  AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
  var wins: CFTypeRef?
  if AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &wins) == .success,
     let first = (wins as? [AXUIElement])?.first {
    AXUIElementPerformAction(first, kAXRaiseAction as CFString)
  }
  usleep(300_000)
}

switch a[2] {
case "id":
  print(w[kCGWindowNumber as String] as! Int)
case "click":
  front()
  let p = at(a[3], a[4])
  post(.leftMouseDown, p); post(.leftMouseUp, p)
case "drag":
  front()
  let p = at(a[3], a[4]), q = at(a[5], a[6])
  post(.leftMouseDown, p)
  for i in 1...12 {
    let t = Double(i) / 12
    post(.leftMouseDragged, CGPoint(x: p.x + (q.x - p.x) * t, y: p.y + (q.y - p.y) * t))
  }
  post(.leftMouseUp, q)
case "key":
  front()
  let codes: [String: CGKeyCode] = [
    "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11, "q": 12, "w": 13,
    "e": 14, "r": 15, "y": 16, "t": 17, "o": 31, "u": 32, "i": 34, "p": 35, "l": 37, "j": 38, "k": 40, "n": 45,
    "m": 46, "1": 18, "2": 19, "3": 20, "4": 21, "5": 23, "6": 22, "7": 26, "8": 28, "9": 25, "0": 29,
    "enter": 36, "tab": 48, "space": 49, "backspace": 51, "escape": 53, "delete": 117, "home": 115, "end": 119,
    "left": 123, "right": 124, "down": 125, "up": 126, ".": 47, ",": 43, "/": 44,
  ]
  let mods: [String: CGEventFlags] = [
    "cmd": .maskCommand, "shift": .maskShift, "alt": .maskAlternate, "ctrl": .maskControl,
  ]
  var parts = a[3].split(separator: "-").map(String.init)
  guard let code = codes[parts.removeLast()] else { fail("unknown key in \(a[3])") }
  var flags: CGEventFlags = []
  for m in parts {
    guard let f = mods[m] else { fail("unknown modifier \(m) in \(a[3])") }
    flags.insert(f)
  }
  for down in [true, false] {
    let e = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
    e.flags = flags
    e.post(tap: .cghidEventTap)
    usleep(80_000)
  }
default:
  fail("unknown verb \(a[2])")
}
