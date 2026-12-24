//! The December version of the header: the terminal in a snowy crimson dusk.

use crate::{Repo, terminal};
use std::{f32::consts::TAU, fmt::Write};

const WIDTH: f32 = 846.0;
/// When the terminal's program "runs" and the lights come on.
const LIGHTS_ON: f32 = 6.9;

const BULBS: [&str; 3] = ["#ff3b35", "#fff0dc", "#3fce82"];

const HEAD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 846 640" width="846" height="640" role="img" aria-labelledby="t" font-family="ui-monospace,SFMono-Regular,'Cascadia Code',Consolas,Menlo,'DejaVu Sans Mono',monospace" font-size="16">
<title id="t">Hey, I'm Fanisus. I force electrons to do math. A snowy Christmas night around a terminal.</title>
<defs>
<linearGradient id="sky" x2="0" y2="1"><stop stop-color="#1b0a18"/><stop offset=".55" stop-color="#5c1a2b"/><stop offset="1" stop-color="#cf776f"/></linearGradient>
<linearGradient id="snow" x2="0" y2="1"><stop stop-color="#fff"/><stop offset="1" stop-color="#efc9cb"/></linearGradient>
<linearGradient id="fir" x2="0" y2="1"><stop stop-color="#2f7d55"/><stop offset="1" stop-color="#114031"/></linearGradient>
<radialGradient id="halo"><stop stop-color="#ffe0d6" stop-opacity=".55"/><stop offset="1" stop-color="#ffe0d6" stop-opacity="0"/></radialGradient>
<clipPath id="card"><rect width="846" height="640" rx="12"/></clipPath>
<g id="flake" fill="none" stroke="#fff" stroke-width="1.3" stroke-linecap="round"><g id="arm"><path d="M0 0V-10M0-4.5l-2.8-2.6M0-4.5l2.8-2.6M0-7.6l-1.8-1.7M0-7.6l1.8-1.7"/></g><use href="#arm" transform="rotate(60)"/><use href="#arm" transform="rotate(120)"/><use href="#arm" transform="rotate(180)"/><use href="#arm" transform="rotate(240)"/><use href="#arm" transform="rotate(300)"/></g>
<g id="deer"><path d="M2 9l-3 7M5 9l1 7M15 9l-1 7M18 8l4 6M3 6Q10 4 17 6L22-1l4 1.500-3 3-3 6Q11 12 3 10zM22-1l-2-5m1 3l-4-1M23-1l2-5m-1 3l4-1" fill="#ffdf9e" stroke="#ffdf9e" stroke-width="1.300" stroke-linejoin="round" stroke-linecap="round"/></g>
</defs>
<style>
.s{animation:show .01s linear both}
.t{transform-box:fill-box;transform-origin:left}
.fall{animation:fall linear infinite}
.sway{animation:sway ease-in-out infinite alternate}
.spin{animation:spin linear infinite}
.tw{animation:twinkle ease-in-out infinite alternate}
.pile{animation:pile 40s ease-out both;transform-box:fill-box;transform-origin:bottom}
.sleigh{animation:sleigh 24s linear 2s infinite both}
.claw{animation:wave 1.1s ease-in-out infinite alternate}
.blink{animation:blink 4.500s linear infinite;transform-box:fill-box;transform-origin:center}
@keyframes show{from{opacity:0}to{opacity:1}}
@keyframes type{from{transform:scaleX(0)}to{transform:scaleX(1)}}
@keyframes fall{from{transform:translateY(-20px)}to{transform:translateY(660px)}}
@keyframes sway{from{transform:translateX(-14px)}to{transform:translateX(14px)}}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes twinkle{from{opacity:1}to{opacity:.35}}
@keyframes pile{from{transform:scaleY(.35)}to{transform:scaleY(1)}}
@keyframes sleigh{0%{transform:translate(-190px,74px) rotate(-5deg)}45%{transform:translate(480px,24px) rotate(-1deg)}75%,100%{transform:translate(930px,40px) rotate(4deg)}}
@keyframes wave{from{transform:rotate(-8deg)}to{transform:rotate(16deg)}}
@keyframes blink{0%,94%,100%{transform:scaleY(1)}97%{transform:scaleY(.1)}}
@media (prefers-reduced-motion:reduce){.s,.t,.pile{animation:none!important}.fall,.sway,.spin,.tw,.sleigh,.claw,.blink{animation-play-state:paused!important}}
</style>
<g clip-path="url(#card)">
<rect width="846" height="640" fill="url(#sky)"/>
"##;

const MOON_AND_SLEIGH: &str = r##"<circle cx="752" cy="92" r="105" fill="url(#halo)"/><circle cx="752" cy="92" r="37" fill="#ffece2"/><g fill="#f3cfc4"><circle cx="740" cy="82" r="7"/><circle cx="765" cy="99" r="9"/><circle cx="748" cy="110" r="4"/></g>
<g class="sleigh"><path d="M36 9Q80 16 140 6" fill="none" stroke="#ffdf9e" stroke-width=".8"/><use href="#deer" x="60" y="2"/><use href="#deer" x="92"/><use href="#deer" x="124" y="-3"/><circle cx="150" cy="-2.500" r="2" fill="#ff5a52"/><path d="M0 0Q-2 14 10 15H30Q38 14 38 4L32 6Q28 9 18 6 8 4 6-2z" fill="#c8171a"/><path d="M-2 20H34q8 0 8-7M8 15v5M28 15v5" fill="none" stroke="#ffdf9e" stroke-width="1.800" stroke-linecap="round"/><circle cx="10" cy="-1" r="7" fill="#8a5a34"/><path d="M17 6q0-9 7-9t7 9z" fill="#c8171a"/><circle cx="24" cy="-6" r="4" fill="#ffd9b8"/><path d="M20-7q3-8 9-3l-1 3z" fill="#c8171a"/><path d="M20.500-4q3.500 6 7 0z" fill="#fff"/></g>
"##;

/// A crab in a Santa hat, sitting on the terminal. Its origin is where it sits.
const CRAB: &str = r##"<g transform="translate(178 88)">
<g stroke="#a3211f" stroke-width="4" stroke-linecap="round" fill="none"><path d="M-24-9l-12 8M-17-6l-8 8M24-9l12 8M17-6l8 8"/></g>
<g class="claw" style="transform-origin:-28px -18px"><path d="M-28-18q-14-2-16-13" stroke="#d93a36" stroke-width="6" fill="none" stroke-linecap="round"/><path d="M-44-29q-14-4-11-18 3-8 10-8l-2 11 9-8q7 8 2 17-3 5-8 6z" fill="#f5504a"/></g>
<g class="claw" style="transform-origin:28px -18px;animation-delay:-.6s"><path d="M28-18q14-2 16-13" stroke="#d93a36" stroke-width="6" fill="none" stroke-linecap="round"/><path d="M44-29q14-4 11-18-3-8-10-8l2 11-9-8q-7 8-2 17 3 5 8 6z" fill="#f5504a"/></g>
<path d="M-37-15l5-5-2-7 7-1 1-7 7 2 4-6 6 4 6-4 0 0 6 4 5 0 4 0 5 2 1 7 7 1-2 7 5 5q-4 16-36 16T-37-15z" fill="#f5504a"/>
<path d="M-31-9q8 9 31 9t31-9q-3 10-31 10T-31-9z" fill="#c42e2b"/>
<g class="blink"><ellipse cx="-9" cy="-20" rx="6" ry="7.500" fill="#1b1210"/><ellipse cx="9" cy="-20" rx="6" ry="7.500" fill="#1b1210"/><circle cx="-7" cy="-23" r="2.300" fill="#fff"/><circle cx="11" cy="-23" r="2.300" fill="#fff"/></g>
<path d="M-6-9q6 6 12 0" stroke="#1b1210" stroke-width="2" fill="none" stroke-linecap="round"/><circle cx="-18" cy="-12" r="3.500" fill="#ffa9a0"/><circle cx="18" cy="-12" r="3.500" fill="#ffa9a0"/>
<path d="M-20-34Q-14-62 8-64q17 0 23 17-10-6-14-3 3 8 3 16z" fill="#ae0b09"/><path d="M8-64q-9 8-6 30h-8q-4-20 14-30z" fill="#7d0706"/><rect x="-25" y="-39" width="50" height="11" rx="5.500" fill="#fff"/><circle cx="32" cy="-45" r="6.500" fill="#fff"/>
</g>
"##;

const TERMINAL_WINDOW: &str = r##"<g transform="translate(40 92)"><rect x="-1" y="5" width="622" height="452" rx="11" fill="#1a050c" opacity=".35"/><rect x=".5" y=".5" width="619" height="459" rx="10" fill="#140a0f" fill-opacity=".88" stroke="#f0b3ae" stroke-opacity=".45"/><path d="M.5 46.500H619.500" stroke="#f0b3ae" stroke-opacity=".3"/>
<g transform="translate(0 8)">
"##;

const PILE: &str = r##"<path class="pile" d="M32 98Q30 86 46 84 62 74 92 79 120 70 150 78 190 72 222 80 262 68 300 77 340 73 372 80 410 66 452 76 492 71 520 79 560 69 596 77 640 72 656 84 672 88 668 98 660 106 652 98 640 95 634 102 626 108 618 98 540 94 470 98 462 104 454 98 330 94 250 98 242 107 233 98 140 95 72 98 64 106 56 98 48 95 44 101 36 106 32 98z" fill="url(#snow)"/>
"##;

const GIFTS: &str = r##"<g transform="translate(664 574)"><rect width="42" height="34" rx="2" fill="#ae0b09"/><path d="M17 0h8v34h-8z" fill="#fff0e6"/><rect x="-3" y="-7" width="48" height="10" rx="2" fill="#cc1a18"/><path d="M17-7h8V3h-8z" fill="#ffffff"/><path d="M21-7q-15-1-12-9t12 9q15-1 12-9T21-7z" fill="none" stroke="#fff0e6" stroke-width="3.500"/></g>
<g transform="translate(796 582)"><rect width="34" height="28" rx="2" fill="#1f7a52"/><path d="M0 10h34v7H0zM14 0h7v28h-7z" fill="#fff0e6"/><path d="M17.500 0q-12-1-10-7t10 7q12-1 10-7t-10 7z" fill="none" stroke="#fff0e6" stroke-width="3"/></g>
"##;

const FRONT_SNOW: &str = r##"<path d="M0 560Q60 540 130 553 230 566 330 552 450 538 560 545 640 536 690 578 750 608 846 588V640H0z" fill="url(#snow)"/><path d="M0 598Q120 574 260 594 420 616 580 604 720 596 846 616V640H0z" fill="#fff" opacity=".75"/>
"##;

pub fn render(repos: &[Repo], contributions: u64) -> String {
    // Fixed seed: the scene only changes when the data does.
    let mut rng = Rng(0x2512_2412);
    let mut svg = String::from(HEAD);
    stars(&mut svg, &mut rng);
    svg.push_str(MOON_AND_SLEIGH);
    hills(&mut svg, &mut rng);
    dots(&mut svg, &mut rng, 70, (0.8, 1.7), (15.0, 24.0), 0.6);
    dots(&mut svg, &mut rng, 55, (1.8, 3.2), (9.0, 14.0), 0.85);

    svg.push_str(TERMINAL_WINDOW);
    terminal::session(&mut svg, "-F snow", repos, contributions);
    svg.push_str("</g>\n");
    string_lights(&mut svg);
    svg.push_str("</g>\n");
    svg.push_str(PILE);
    svg.push_str(CRAB);

    tree(&mut svg);
    svg.push_str(FRONT_SNOW);
    svg.push_str(GIFTS);
    crystals(&mut svg, &mut rng);
    dots(&mut svg, &mut rng, 16, (2.4, 3.8), (6.5, 9.0), 0.9);
    svg.push_str("</g>\n</svg>\n");
    svg
}

fn stars(svg: &mut String, rng: &mut Rng) {
    svg.push_str(r##"<g fill="#fff">"##);
    for _ in 0..60 {
        let (x, y, r) = (
            rng.range(0.0, WIDTH),
            rng.range(4.0, 330.0),
            rng.range(0.5, 1.4),
        );
        let (time, delay) = (rng.range(1.2, 3.8), rng.range(0.0, 4.0));
        write!(svg, r#"<circle class="tw" cx="{x:.0}" cy="{y:.0}" r="{r:.1}" style="animation-duration:{time:.1}s;animation-delay:-{delay:.1}s"/>"#).unwrap();
    }
    svg.push_str("</g>\n");
}

/// Two ridges of snow-dusted firs behind the terminal.
fn hills(svg: &mut String, rng: &mut Rng) {
    let ridges = [
        (
            "M0 470Q140 400 300 450 470 500 620 430 740 390 846 440V640H0z",
            "#c98a8c",
            "#5a2f3f",
            440.0,
            0.8,
        ),
        (
            "M0 540Q120 480 280 520 480 560 640 500 760 470 846 510V640H0z",
            "#e6bcbc",
            "#1f4a3d",
            515.0,
            1.25,
        ),
    ];
    for (ridge, snow, fir, base, scale) in ridges {
        write!(svg, r#"<path d="{ridge}" fill="{snow}"/>"#).unwrap();
        let mut x = -6.0;
        while x < WIDTH {
            let y = base + rng.range(-8.0, 22.0);
            let size = scale * rng.range(0.8, 1.35);
            write!(svg, r##"<g transform="translate({x:.0} {y:.0}) scale({size:.2})"><path d="M0-52L9-34H5L14-17H8L18 0H-18L-8-17H-14L-5-34H-9z" fill="{fir}"/><path d="M0-52L9-34 3-37 0-33-4-37-9-34zM8-17l10 17-8-4-5 3-5-4-6 4-4-3-8 4 10-17 5 6 4-3 4 4z" fill="#fff1f0" opacity=".75"/></g>"##).unwrap();
            x += rng.range(20.0, 46.0) * scale;
        }
        svg.push('\n');
    }
}

/// Round flakes. The negative delay starts each one partway down.
fn dots(
    svg: &mut String,
    rng: &mut Rng,
    count: u32,
    size: (f32, f32),
    time: (f32, f32),
    opacity: f32,
) {
    write!(svg, r##"<g fill="#fff" opacity="{opacity}">"##).unwrap();
    for _ in 0..count {
        let (x, r) = (rng.range(0.0, WIDTH), rng.range(size.0, size.1));
        falling(
            svg,
            rng,
            time,
            &format!(r#"<circle cx="{x:.0}" r="{r:.1}"/>"#),
        );
    }
    svg.push_str("</g>\n");
}

/// Large six-armed flakes in front of everything, kept to the sides of the text.
fn crystals(svg: &mut String, rng: &mut Rng) {
    for i in 0..16 {
        let x = match i {
            0..3 => rng.range(6.0, 50.0),
            _ => 480.0 + (i as f32 - 3.0 + rng.range(0.2, 0.8)) * (WIDTH - 480.0) / 13.0,
        };
        let (scale, turn) = (rng.range(0.6, 1.25), rng.range(7.0, 16.0));
        let flake = format!(
            r##"<g transform="translate({x:.0}) scale({scale:.2})"><use class="spin" href="#flake" style="animation-duration:{turn:.1}s"/></g>"##
        );
        falling(svg, rng, (10.0, 17.0), &flake);
    }
    svg.push('\n');
}

fn falling(svg: &mut String, rng: &mut Rng, time: (f32, f32), shape: &str) {
    let fall = rng.range(time.0, time.1);
    let (start, sway) = (rng.range(0.0, fall), rng.range(2.0, 4.5));
    write!(svg, r#"<g class="fall" style="animation-duration:{fall:.1}s;animation-delay:-{start:.1}s"><g class="sway" style="animation-duration:{sway:.1}s;animation-delay:-{sway:.1}s">{shape}</g></g>"#).unwrap();
}

/// Bulbs on a wire along the terminal's title bar.
fn string_lights(svg: &mut String) {
    const SWAGS: usize = 6;
    const PER_SWAG: usize = 4;
    let span = 620.0 / SWAGS as f32;
    let mut wire = String::from("M0 9");
    for i in 0..SWAGS {
        let x = i as f32 * span;
        write!(wire, "Q{:.1} 31 {:.1} 9", x + span / 2.0, x + span).unwrap();
    }
    write!(
        svg,
        r##"<path d="{wire}" fill="none" stroke="#1f5a40" stroke-width="2.200"/>"##
    )
    .unwrap();
    for i in 0..SWAGS * PER_SWAG {
        let t = ((i % PER_SWAG) as f32 + 0.5) / PER_SWAG as f32;
        let x = ((i / PER_SWAG) as f32 + t) * span;
        let y = 9.0 + 44.0 * t * (1.0 - t);
        bulb(svg, x, y, 1.0, i, LIGHTS_ON + i as f32 * 0.05);
    }
    svg.push('\n');
}

/// A bulb that hangs from `(x, y)`, dark until `on` and twinkling after.
fn bulb(svg: &mut String, x: f32, y: f32, scale: f32, index: usize, on: f32) {
    const GLASS: &str = "M0 3Q5 7 4 12 2.500 17 0 18-2.500 17-4 12-5 7 0 3z";
    let color = BULBS[index % BULBS.len()];
    let time = 0.9 + (index % 3) as f32 * 0.35;
    write!(svg, r##"<g transform="translate({x:.1} {y:.1}) scale({scale})"><path d="{GLASS}" fill="#4a2f38"/><g class="s" style="animation-delay:{on:.2}s"><g class="tw" style="animation-duration:{time:.2}s;animation-delay:-{:.1}s"><circle cy="11" r="15" fill="{color}" opacity=".22"/><circle cy="11" r="9" fill="{color}" opacity=".3"/><path d="{GLASS}" fill="{color}"/><path d="M-1.500 7v5" stroke="#fff" stroke-width="1.500" stroke-linecap="round" opacity=".8"/></g></g><rect x="-2.500" y="-1" width="5" height="5" rx="1" fill="#1f5a40"/></g>"##, (index % 5) as f32 * 0.4).unwrap();
}

fn tree(svg: &mut String) {
    svg.push_str(r##"<g transform="translate(752 604)"><rect x="-11" y="-34" width="22" height="40" fill="#5b3a26"/>"##);
    // Top, bottom and half-width of each tier, lowest first.
    for (top, bottom, w) in [
        (-160.0, -26.0, 88.0),
        (-206.0, -88.0, 72.0),
        (-248.0, -144.0, 55.0),
        (-284.0, -196.0, 37.0),
    ] {
        let (near, mid, far, edge) = (w * 0.25, w * 0.5, w * 0.75, bottom - 8.0);
        write!(svg, r##"<path d="M0 {top}Q{near} {} {w} {edge}Q{far} {} {mid} {bottom}Q{near} {} 0 {bottom}Q-{near} {} -{mid} {bottom}Q-{far} {} -{w} {edge}Q-{near} {} 0 {top}z" fill="url(#fir)"/>"##,
            edge - 30.0, bottom + 9.0, bottom + 11.0, bottom + 11.0, bottom + 9.0, edge - 30.0).unwrap();
        // Snow resting on both shoulders of the tier.
        for side in ["", "scale(-1 1)"] {
            write!(svg, r##"<path transform="{side}" d="M{w} {edge}Q{near} {} 0 {top}Q{near} {} {} {}Q{far} {} {} {}Q{} {} {w} {edge}z" fill="url(#snow)"/>"##,
                edge - 30.0, edge - 16.0, w * 0.52, edge - 14.0, edge - 4.0, w * 0.72, edge - 7.0, w * 0.84, edge + 5.0).unwrap();
        }
    }
    // Red and white only: green bulbs would vanish against the needles.
    let lights = [
        (-62, -44),
        (-34, -36),
        (0, -42),
        (34, -36),
        (62, -44),
        (-46, -102),
        (-16, -96),
        (18, -98),
        (46, -102),
        (-30, -156),
        (2, -152),
        (30, -157),
        (-15, -207),
        (15, -207),
        (0, -246),
    ];
    for (i, (x, y)) in lights.into_iter().enumerate() {
        bulb(
            svg,
            x as f32,
            y as f32,
            0.85,
            i / 2 * 3 + i % 2,
            LIGHTS_ON + 0.3 + i as f32 * 0.08,
        );
    }
    let mut star = String::new();
    for i in 0..10 {
        let (r, angle) = (if i % 2 == 0 { 16.0 } else { 7.0 }, i as f32 * TAU / 10.0);
        write!(star, "{:.1},{:.1} ", r * angle.sin(), -r * angle.cos()).unwrap();
    }
    write!(svg, r##"<g transform="translate(0 -290)"><circle class="tw" r="46" fill="url(#halo)" style="animation-duration:1.800s"/><polygon points="{star}" fill="#ffd35c" stroke="#fff1bd" stroke-width="1.500" stroke-linejoin="round"/></g></g>"##).unwrap();
    svg.push('\n');
}

/// Xorshift: enough randomness to scatter snow.
pub struct Rng(pub u32);

impl Rng {
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        low + (high - low) * (self.0 as f32 / u32::MAX as f32)
    }
}
