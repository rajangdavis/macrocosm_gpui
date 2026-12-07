# typed: true
# Colours from one seed (a pedal's enclosure colour), as 0xRRGGBB. The work is in OKLab (Björn Ottosson, 2020), where
# equal steps of lightness look equal and a hue is an angle: `shade` moves lightness away from the seed's own, `turn`
# rotates the hue (the trig), `on` picks the text colour. The Rust is palette.rs; the Ruby bodies are the reference.
module Palette
  extend T::Sig
  extend GpuiDsl::BindingDsl

  rust_file "palette.rs", as: :palette_rt

  # Black or white, whichever reads better on `seed` (WCAG contrast). One of the two always reaches 4.58:1.
  rust "palette_rt::on(seed)"
  sig { params(seed: I64).returns(I64) }
  def self.on(seed)
    r, g, b = linear(seed)
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    1.05 / (y + 0.05) >= (y + 0.05) / 0.05 ? 0xffffff : 0x000000
  end
  example :on, 0xffffff, expect: 0x000000
  example :on, 0x000000, expect: 0xffffff
  example :on, 0x286bb3, expect: 0xffffff
  example :on, 0xdeae1b, expect: 0x000000
  example :on, 0xcfcfcf, expect: 0x000000

  # The seed with its lightness moved `amount` percent away from its own: darker for a light seed (L above 0.6),
  # lighter for a dark one. Hue and chroma stay; a colour outside sRGB is clipped.
  rust "palette_rt::shade(seed, amount)"
  sig { params(seed: I64, amount: I64).returns(I64) }
  def self.shade(seed, amount)
    l, a, b = oklab(linear(seed))
    d = amount / 100.0
    pack(rgb([(l > 0.6 ? l - d : l + d).clamp(0.0, 1.0), a, b]))
  end
  example :shade, 0x000000, 0, expect: 0x000000
  example :shade, 0xffffff, 0, expect: 0xffffff

  # The seed shaded (as `shade`) just far enough to reach `ratio` WCAG contrast against the seed itself, in 1% steps:
  # a well, a track or a border that reads the same on a black enclosure as on a yellow one. The full shade when no
  # step reaches it.
  rust "palette_rt::shade_to(seed, ratio)"
  sig { params(seed: I64, ratio: Float).returns(I64) }
  def self.shade_to(seed, ratio) = (0..100).map { |a| shade(seed, a) }.find { |c| contrast(c, seed) >= ratio } || shade(seed, 100)
  example :shade_to, 0x000000, 1.0, expect: 0x000000
  example :shade_to, 0xffffff, 1.0, expect: 0xffffff

  # The seed with its hue turned `degrees` around the OKLab circle; lightness and chroma stay. A grey has no hue, so
  # it stays grey.
  rust "palette_rt::turn(seed, degrees)"
  sig { params(seed: I64, degrees: I64).returns(I64) }
  def self.turn(seed, degrees)
    l, a, b = oklab(linear(seed))
    t = degrees * Math::PI / 180.0
    pack(rgb([l, a * Math.cos(t) - b * Math.sin(t), a * Math.sin(t) + b * Math.cos(t)]))
  end
  example :turn, 0x000000, 90, expect: 0x000000
  example :turn, 0x808080, 180, expect: 0x808080

  # WCAG-verified FUI console theme tokens for mode ("bio" | "tokyo" | "orbital") and appearance ("dark" | "light").
  rust "palette_rt::canvas(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.canvas(mode, appearance) = theme_tokens(mode, appearance)[:canvas]
  example :canvas, "bio", "dark", expect: 0x050a07
  example :canvas, "bio", "light", expect: 0xf4f1e8
  example :canvas, "tokyo", "dark", expect: 0x0b0c0e
  example :canvas, "orbital", "light", expect: 0xedf1f7

  rust "palette_rt::panel(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.panel(mode, appearance) = theme_tokens(mode, appearance)[:panel]
  example :panel, "bio", "dark", expect: 0x0a140e
  example :panel, "tokyo", "light", expect: 0xf8f7f4

  rust "palette_rt::recess(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.recess(mode, appearance) = theme_tokens(mode, appearance)[:recess]
  example :recess, "bio", "dark", expect: 0x101e16
  example :recess, "orbital", "dark", expect: 0x131c36

  rust "palette_rt::mono_body(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.mono_body(mode, appearance) = theme_tokens(mode, appearance)[:mono_body]
  example :mono_body, "bio", "dark", expect: 0x0c1711
  example :mono_body, "bio", "light", expect: 0xe6e1d3

  rust "palette_rt::ink(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.ink(mode, appearance) = theme_tokens(mode, appearance)[:ink]
  example :ink, "bio", "dark", expect: 0xecf8ef
  example :ink, "tokyo", "light", expect: 0x121316

  rust "palette_rt::muted(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.muted(mode, appearance) = theme_tokens(mode, appearance)[:muted]
  example :muted, "bio", "dark", expect: 0x8fb49a
  example :muted, "orbital", "light", expect: 0x45536b

  rust "palette_rt::border(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.border(mode, appearance) = theme_tokens(mode, appearance)[:border]
  example :border, "bio", "dark", expect: 0x1f3a28
  example :border, "tokyo", "dark", expect: 0x2c313a

  rust "palette_rt::border_strong(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.border_strong(mode, appearance) = theme_tokens(mode, appearance)[:border_strong]
  example :border_strong, "bio", "dark", expect: 0x568566
  example :border_strong, "orbital", "dark", expect: 0x5c78ad

  rust "palette_rt::accent(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.accent(mode, appearance) = theme_tokens(mode, appearance)[:accent]
  example :accent, "bio", "dark", expect: 0xa8ff2e
  example :accent, "bio", "light", expect: 0x0b57d0
  example :accent, "tokyo", "dark", expect: 0xff5a3c
  example :accent, "orbital", "dark", expect: 0x4cc9f0

  rust "palette_rt::accent_ink(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.accent_ink(mode, appearance) = theme_tokens(mode, appearance)[:accent_ink]
  example :accent_ink, "bio", "dark", expect: 0x041107
  example :accent_ink, "bio", "light", expect: 0xffffff

  rust "palette_rt::signal(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.signal(mode, appearance) = theme_tokens(mode, appearance)[:signal]
  example :signal, "bio", "dark", expect: 0xff6e8e
  example :signal, "tokyo", "light", expect: 0x8a4200

  rust "palette_rt::hover(mode, appearance)"
  sig { params(mode: String, appearance: String).returns(I64) }
  def self.hover(mode, appearance) = theme_tokens(mode, appearance)[:hover]
  example :hover, "bio", "dark", expect: 0x172b1f
  example :hover, "orbital", "light", expect: 0xd2dbe9

  rust "palette_rt::mode_label(mode)"
  sig { params(mode: String).returns(String) }
  def self.mode_label(mode)
    case mode.strip.downcase
    when "tokyo" then "TOKYO RACK"
    when "orbital" then "ORBITAL"
    else "BIO-WIRED"
    end
  end
  example :mode_label, "bio", expect: "BIO-WIRED"
  example :mode_label, "tokyo", expect: "TOKYO RACK"
  example :mode_label, "orbital", expect: "ORBITAL"
  example :mode_label, "", expect: "BIO-WIRED"

  # Safe font family helpers: read exact TTF name-table families from bundled fonts/ when present, otherwise Menlo.
  rust "palette_rt::font_display()"
  sig { returns(String) }
  def self.font_display = "Menlo"

  rust "palette_rt::font_ui(mode)"
  sig { params(mode: String).returns(String) }
  def self.font_ui(mode) = "Menlo"

  rust "palette_rt::font_hud()"
  sig { returns(String) }
  def self.font_hud = "Menlo"

  rust "palette_rt::font_mono()"
  sig { returns(String) }
  def self.font_mono = "Menlo"

  # Helpers for the bodies above (no sig, no rust: Ruby only).
  def self.theme_tokens(mode, appearance)
    light = appearance.strip.downcase == "light"
    case mode.strip.downcase
    when "tokyo"
      light ? {
        canvas: 0xefede8, panel: 0xf8f7f4, recess: 0xe3e0d8, mono_body: 0xdcd9d0,
        ink: 0x121316, muted: 0x4c5059, border: 0xc2beb3, border_strong: 0x575b66,
        accent: 0xb82914, accent_ink: 0xffffff, signal: 0x8a4200, hover: 0xd6d2c8
      } : {
        canvas: 0x0b0c0e, panel: 0x131519, recess: 0x1b1e24, mono_body: 0x16181d,
        ink: 0xf2f4f7, muted: 0x9ba3b0, border: 0x2c313a, border_strong: 0x707887,
        accent: 0xff5a3c, accent_ink: 0x0b0c0e, signal: 0xffb84d, hover: 0x232730
      }
    when "orbital"
      light ? {
        canvas: 0xedf1f7, panel: 0xf7f9fc, recess: 0xe0e6f0, mono_body: 0xd8e0ec,
        ink: 0x101726, muted: 0x45536b, border: 0xbcc7d9, border_strong: 0x52627d,
        accent: 0x1e4db7, accent_ink: 0xffffff, signal: 0x5b31b5, hover: 0xd2dbe9
      } : {
        canvas: 0x060914, panel: 0x0c1224, recess: 0x131c36, mono_body: 0x0f172e,
        ink: 0xeef4ff, muted: 0x93a8cc, border: 0x223259, border_strong: 0x5c78ad,
        accent: 0x4cc9f0, accent_ink: 0x040b17, signal: 0xc89eff, hover: 0x1a2647
      }
    else
      light ? {
        canvas: 0xf4f1e8, panel: 0xfbf9f4, recess: 0xe9e4d6, mono_body: 0xe6e1d3,
        ink: 0x141821, muted: 0x4a5466, border: 0xc7c0ae, border_strong: 0x5b6475,
        accent: 0x0b57d0, accent_ink: 0xffffff, signal: 0xb42e17, hover: 0xded8c7
      } : {
        canvas: 0x050a07, panel: 0x0a140e, recess: 0x101e16, mono_body: 0x0c1711,
        ink: 0xecf8ef, muted: 0x8fb49a, border: 0x1f3a28, border_strong: 0x568566,
        accent: 0xa8ff2e, accent_ink: 0x041107, signal: 0xff6e8e, hover: 0x172b1f
      }
    end
  end
  def self.contrast(c1, c2)
    y1, y2 = [c1, c2].map { |c| r, g, b = linear(c); 0.2126 * r + 0.7152 * g + 0.0722 * b }
    (y1 > y2 ? y1 + 0.05 : y2 + 0.05) / (y1 > y2 ? y2 + 0.05 : y1 + 0.05)
  end

  def self.linear(c)
    [16, 8, 0].map do |s|
      v = ((c >> s) & 255) / 255.0
      v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055)**2.4
    end
  end

  def self.oklab((r, g, b))
    l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
     1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
     0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s]
  end

  def self.rgb((ll, a, bb))
    l = (ll + 0.3963377774 * a + 0.2158037573 * bb)**3
    m = (ll - 0.1055613458 * a - 0.0638541728 * bb)**3
    s = (ll - 0.0894841775 * a - 1.2914855480 * bb)**3
    [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
     -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
     -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s]
  end

  def self.pack(lin)
    lin.map do |v|
      c = v <= 0.0031308 ? 12.92 * v : 1.055 * (v**(1 / 2.4)) - 0.055
      (c.clamp(0.0, 1.0) * 255).round
    end.then { |r, g, b| (r << 16) | (g << 8) | b }
  end
end
