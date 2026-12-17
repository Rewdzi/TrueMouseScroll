"""Generate True Mouse Scroll icon, animated before/after banner GIF, and log preview.

Requires Pillow (documentation and icon asset tooling only; the app itself has
no Python or third-party dependencies).
"""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
FONT_UI = Path(r"C:\Windows\Fonts\segoeui.ttf")
FONT_UI_BOLD = Path(r"C:\Windows\Fonts\segoeuib.ttf")
FONT_MONO = Path(r"C:\Windows\Fonts\consola.ttf")


def load_font(path: Path, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(path), size)


def ease_out_cubic(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return 1.0 - (1.0 - t) ** 3


def render_icon() -> None:
    """Render a crisp 2x-supersampled mouse-wheel badge icon (PNG + multi-size ICO)."""
    s = 1024
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # Rounded dark badge with subtle border
    pad = 44
    d.rounded_rectangle((pad, pad, s - pad, s - pad), radius=210, fill="#0d1526", outline="#2dd4bf", width=18)

    # Subtle inner ring
    d.rounded_rectangle((pad + 28, pad + 28, s - pad - 28, s - pad - 28), radius=184, outline="#1e293b", width=8)

    # Minimalist mouse body centered
    mx1, my1, mx2, my2 = 300, 190, 724, 834
    d.rounded_rectangle((mx1, my1, mx2, my2), radius=212, fill="#162238", outline="#e2e8f0", width=24)

    # Button divider line
    mid_y = 440
    d.line((mx1 + 18, mid_y, mx2 - 18, mid_y), fill="#475569", width=14)
    d.line((s // 2, my1 + 18, s // 2, mid_y), fill="#475569", width=14)

    # Glowing scroll wheel pill
    wx1, wy1, wx2, wy2 = 468, 274, 556, 424
    d.rounded_rectangle((wx1 - 10, wy1 - 10, wx2 + 10, wy2 + 10), radius=54, fill="#0f3d3e")
    d.rounded_rectangle((wx1, wy1, wx2, wy2), radius=44, fill="#2dd4bf", outline="#ccfbf1", width=8)
    # Wheel notch lines
    for ny in (312, 349, 386):
        d.line((wx1 + 18, ny, wx2 - 18, ny), fill="#0d1526", width=8)

    # Bold UP and DOWN true-direction chevrons below divider
    cx = s // 2
    # Up chevron
    d.line([(cx - 88, 595), (cx, 512), (cx + 88, 595)], fill="#34d399", width=28, joint="curve")
    # Down chevron
    d.line([(cx - 88, 675), (cx, 758), (cx + 88, 675)], fill="#38bdf8", width=28, joint="curve")

    png_512 = img.resize((512, 512), Image.Resampling.LANCZOS)
    png_512.save(ASSETS / "TrueMouseScroll.png", optimize=True)

    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    png_512.save(ASSETS / "TrueMouseScroll.ico", format="ICO", sizes=ico_sizes)


def render_diagnostics() -> None:
    """Render a clean preview of the Live Scroll Log window."""
    w, h = 1160, 720
    img = Image.new("RGB", (w, h), "#0b1120")
    d = ImageDraw.Draw(img)

    d.rounded_rectangle((18, 18, w - 18, h - 18), radius=14, fill="#111827", outline="#334155", width=2)
    d.rounded_rectangle((18, 18, w - 18, 68), radius=14, fill="#1e293b")
    d.rectangle((18, 52, w - 18, 68), fill="#1e293b")
    d.ellipse((38, 36, 50, 48), fill="#ef4444")
    d.ellipse((58, 36, 70, 48), fill="#f59e0b")
    d.ellipse((78, 36, 90, 48), fill="#10b981")
    d.text((112, 30), "True Mouse Scroll — Live Scroll Log", font=load_font(FONT_UI_BOLD, 20), fill="#f8fafc")

    lines = [
        "TRUE MOUSE SCROLL - LIVE SCROLL LOG",
        "=====================================",
        "Mode:                 Fixed wait + Auto-fix wrong ticks",
        "Wait time:            1.2 sec (1200 ms)",
        "Events since reset:   287",
        "Glitches caught:      25",
        "Auto-fixed forward:   25",
        "Fast reversals:       2",
        "Hook recoveries:      0",
        "",
        "The newest event is shown first. History exists only in memory.",
        "SEQ     AGE      DIR   DELTA  GAP    WAIT   RESULT",
        "---------------------------------------------------------------",
        "  287     0.8s  UP      120    14ms  1200ms  accepted: continuing",
        "  286     0.8s  UP      120    12ms  1200ms  accepted: continuing",
        "  285     0.9s  UP      120    18ms  1200ms  accepted: continuing",
        "  284     1.1s  DOWN   -120    61ms  1200ms  CONVERTED: glitch forward",
        "  283     1.2s  DOWN   -120   204ms  1200ms  CONVERTED: instant forward (1/3)",
        "  282     1.4s  UP      120    22ms  1200ms  accepted: continuing",
        "  281     1.4s  UP      120    11ms  1200ms  accepted: continuing",
        "  280     1.4s  UP      120    10ms  1200ms  accepted: continuing",
        "  279     1.6s  DOWN   -120   169ms  1200ms  CONVERTED: instant forward (1/3)",
        "  278     1.8s  UP      120    15ms  1200ms  accepted: continuing",
    ]
    mono = load_font(FONT_MONO, 18)
    y = 88
    for idx, line in enumerate(lines):
        color = "#e2e8f0"
        if "CONVERTED" in line:
            color = "#2dd4bf"
        elif "accepted:" in line:
            color = "#86efac"
        elif idx == 0:
            color = "#38bdf8"
        elif idx in (10, 11, 12):
            color = "#94a3b8"
        d.text((44, y), line, font=mono, fill=color)
        y += 24

    img.save(ASSETS / "diagnostics.png", optimize=True)


def draw_feed_panel(
    img: Image.Image,
    d: ImageDraw.ImageDraw,
    box,
    tag_text: str,
    tag_bg: str,
    tag_fg: str,
    header_tint: str,
    title: str,
    subtitle: str,
    scroll_pos: float,
    accent: str,
    badge_text: str = "",
    badge_bg: str = "",
    badge_fg: str = "",
    badge_icon: str = "",
    flash_outline: str = "",
    direction_up: bool = False,
) -> None:
    x1, y1, x2, y2 = box
    d.rounded_rectangle(box, radius=16, fill="#0f172a")

    # Tinted panel header with large BEFORE / AFTER pill on the left and stacked title + subtitle to its right
    d.rounded_rectangle((x1 + 2, y1 + 2, x2 - 2, y1 + 78), radius=14, fill=header_tint)
    d.rectangle((x1 + 2, y1 + 58, x2 - 2, y1 + 78), fill=header_tint)

    tag_font = load_font(FONT_UI_BOLD, 22)
    tag_tw = int(d.textlength(tag_text, font=tag_font))
    tag_x1, tag_y1 = x1 + 16, y1 + 14
    tag_x2, tag_y2 = tag_x1 + tag_tw + 28, y1 + 64
    d.rounded_rectangle((tag_x1, tag_y1, tag_x2, tag_y2), radius=11, fill=tag_bg)
    d.text((tag_x1 + 14, tag_y1 + 10), tag_text, font=tag_font, fill=tag_fg)

    text_x = tag_x2 + 16
    d.text((text_x, y1 + 14), title, font=load_font(FONT_UI_BOLD, 20), fill="#f8fafc")
    d.text((text_x, y1 + 43), subtitle, font=load_font(FONT_UI, 13), fill="#cbd5e1")

    # Scrollable feed cards rendered onto clipped viewport (3-card cycle = 198px for seamless loop)
    vp_top = y1 + 90
    vp_bot = y2 - 62
    vp_left = x1 + 16
    vp_w = (x2 - 34) - vp_left
    vp_h = vp_bot - vp_top
    vp = Image.new("RGB", (vp_w, vp_h), "#0f172a")
    vd = ImageDraw.Draw(vp)

    card_h = 54
    card_gap = 12
    step = card_h + card_gap  # 66px; 3-card period = 198px
    period = 3 * step
    offset = scroll_pos % period
    avatar_colors = ["#38bdf8", "#a78bfa", "#fbbf24"]
    bar1_widths = [180, 235, 155]
    bar2_widths = [265, 210, 290]

    for i in range(-1, 8):
        cy = int(round(i * step - offset))
        if cy + card_h < 0 or cy > vp_h:
            continue
        idx = i % 3
        vd.rounded_rectangle((0, cy, vp_w - 2, cy + card_h), radius=10, fill="#162235", outline="#24344d", width=1)
        vd.ellipse((14, cy + 12, 44, cy + 42), fill=avatar_colors[idx])
        vd.rounded_rectangle((58, cy + 14, 58 + bar1_widths[idx], cy + 25), radius=5, fill="#cbd5e1")
        vd.rounded_rectangle((58, cy + 33, 58 + bar2_widths[idx], cy + 42), radius=4, fill="#475569")

    img.paste(vp, (vp_left, vp_top))

    # Classic scrollbar track + pill thumb (starts at top, moves down, jumps UP on glitch)
    track_x1, track_x2 = x2 - 20, x2 - 12
    d.rounded_rectangle((track_x1, vp_top, track_x2, vp_bot), radius=4, fill="#1e293b")
    track_h = vp_bot - vp_top
    thumb_h = 58
    norm = max(0.0, min(1.0, scroll_pos / 396.0))
    thumb_y = vp_top + norm * (track_h - thumb_h)
    d.rounded_rectangle((track_x1, int(thumb_y), track_x2, int(thumb_y + thumb_h)), radius=4, fill=accent)

    # Bottom status pill inside panel
    if badge_text:
        d.rounded_rectangle((x1 + 18, y2 - 52, x2 - 18, y2 - 14), radius=10, fill=badge_bg)
        tx = x1 + 34
        if badge_icon == "x":
            ix, iy = x1 + 34, y2 - 33
            d.line((ix, iy - 6, ix + 12, iy + 6), fill=badge_fg, width=3)
            d.line((ix + 12, iy - 6, ix, iy + 6), fill=badge_fg, width=3)
            tx = x1 + 56
        elif badge_icon == "check":
            ix, iy = x1 + 33, y2 - 33
            d.line([(ix, iy), (ix + 5, iy + 5), (ix + 14, iy - 6)], fill=badge_fg, width=3, joint="curve")
            tx = x1 + 56
        d.text((tx, y2 - 44), badge_text, font=load_font(FONT_UI_BOLD, 18), fill=badge_fg)

    # Panel border drawn last so flash highlight wraps evenly
    outline_col = flash_outline if flash_outline else "#334155"
    outline_w = 4 if flash_outline else 2
    d.rounded_rectangle(box, radius=16, outline=outline_col, width=outline_w)


def render_before_after_gif() -> None:
    """Render a smooth, half-second-per-step continuous downward scroll comparison GIF."""
    w, h = 1040, 580
    frames = []

    # 8 steps, 14 frames/step @ 40ms = 560ms per step (4.48s seamless loop, 25 FPS).
    # Right (AFTER): constant smooth +49.5px/step = +396px (2 exact 198px card cycles).
    # Left (BEFORE): +49.5px on 6 DOWN steps, -49.5px on 2 WRONG UP steps = +198px (1 exact cycle).
    steps = [
        ("DOWN", +49.5, +49.5, False),
        ("DOWN", +49.5, +49.5, False),
        ("WRONG UP", -49.5, +49.5, True),
        ("DOWN", +49.5, +49.5, False),
        ("DOWN", +49.5, +49.5, False),
        ("WRONG UP", -49.5, +49.5, True),
        ("DOWN", +49.5, +49.5, False),
        ("DOWN", +49.5, +49.5, False),
    ]

    frames_per_step = 14
    raw_pos = 0.0
    true_pos = 0.0

    for step_idx, (lbl, rd, td, is_glitch) in enumerate(steps):
        start_raw = raw_pos
        start_true = true_pos
        raw_pos += rd
        true_pos += td

        for f in range(frames_per_step):
            # Linear continuous motion so right panel glides with zero stop-start choppiness
            t = (f + 1) / float(frames_per_step)
            cur_true = start_true + td * t
            # Left panel glides normally on DOWN, snaps briskly backwards on WRONG UP
            left_t = ease_out_cubic(min(1.0, t * 1.4)) if is_glitch else t
            cur_raw = start_raw + rd * left_t

            img = Image.new("RGB", (w, h), "#090f1d")
            d = ImageDraw.Draw(img)

            # Top header
            d.text((34, 18), "True Mouse Scroll", font=load_font(FONT_UI_BOLD, 28), fill="#f8fafc")
            d.text((34, 54), "Stops a worn mouse wheel from randomly jumping the wrong way",
                   font=load_font(FONT_UI, 16), fill="#94a3b8")

            # Constant user direction badge
            d.rounded_rectangle((w - 284, 22, w - 34, 64), radius=12, fill="#0c2d48", outline="#38bdf8", width=2)
            d.text((w - 256, 32), "▼  USER SCROLLING DOWN", font=load_font(FONT_UI_BOLD, 16), fill="#7dd3fc")

            prev_was_glitch = step_idx > 0 and steps[step_idx - 1][3]
            show_glitch_badge = is_glitch or (prev_was_glitch and f < frames_per_step // 2)

            if show_glitch_badge:
                left_badge = "Jumped UP!"
                right_badge = "Fixed → DOWN"
                left_bg, left_fg, left_icon = "#450a0a", "#fca5a5", "x"
                right_bg, right_fg, right_icon = "#064e3b", "#6ee7b7", "check"
                left_flash = "#ef4444" if is_glitch else ""
                right_flash = "#10b981" if is_glitch else ""
            else:
                left_badge = "Scrolling down"
                right_badge = "Scrolling down"
                left_bg = right_bg = "#162235"
                left_fg = "#94a3b8"
                right_fg = "#6ee7b7"
                left_icon = right_icon = ""
                left_flash = right_flash = ""

            draw_feed_panel(
                img, d, (34, 90, 504, 488),
                "BEFORE", "#991b1b", "#fef2f2", "#261621",
                "Broken Mouse Wheel",
                "Randomly jumps UP while scrolling down",
                cur_raw, "#ef4444",
                left_badge, left_bg, left_fg, left_icon, left_flash,
                direction_up=is_glitch,
            )
            draw_feed_panel(
                img, d, (536, 90, 1006, 488),
                "AFTER", "#065f46", "#ecfdf5", "#132a27",
                "With True Mouse Scroll",
                "Fixes wrong jumps — keeps scrolling smoothly",
                cur_true, "#10b981",
                right_badge, right_bg, right_fg, right_icon, right_flash,
                direction_up=False,
            )

            # Bottom mouse scroll direction timeline
            d.text((28, 514), "Mouse scroll direction:", font=load_font(FONT_UI_BOLD, 14), fill="#64748b")
            start_x = 224
            spacing = 107
            d.line((start_x, 524, start_x + 7 * spacing, 524), fill="#334155", width=2)
            for i, (s_lbl, _, _, g) in enumerate(steps):
                cx = start_x + i * spacing
                active = i == step_idx
                passed = i < step_idx
                if g:
                    dot_col = "#ef4444" if (active or passed) else "#7f1d1d"
                    txt_col = "#fca5a5" if active else "#f87171"
                else:
                    dot_col = "#2dd4bf" if (active or passed) else "#334155"
                    txt_col = "#f8fafc" if active else "#94a3b8"
                r = 10 if active else 7
                d.ellipse((cx - r, 524 - r, cx + r, 524 + r), fill=dot_col, outline="#f8fafc" if active else None, width=2 if active else 0)
                fnt = load_font(FONT_UI_BOLD if active else FONT_UI, 13)
                tw = d.textlength(s_lbl, font=fnt)
                d.text((cx - tw / 2, 542), s_lbl, font=fnt, fill=txt_col)

            frames.append(img.quantize(colors=128, method=Image.Quantize.MEDIANCUT))

    frames[0].save(
        ASSETS / "before-after.gif",
        save_all=True,
        append_images=frames[1:],
        duration=40,
        loop=0,
        optimize=True,
        disposal=2,
    )


if __name__ == "__main__":
    ASSETS.mkdir(parents=True, exist_ok=True)
    render_icon()
    render_diagnostics()
    render_before_after_gif()
    print("Rendered TrueMouseScroll.png, TrueMouseScroll.ico, diagnostics.png, and before-after.gif")
