//! The December version of the header: the terminal in falling snow, with a snowman.

use crate::{Repo, rng::Rng, terminal};
use std::fmt::Write;

const WIDTH: f32 = 846.0;
const HEAD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 846 640" width="846" height="640" role="img" aria-labelledby="t" font-family="ui-monospace,SFMono-Regular,'Cascadia Code',Consolas,Menlo,'DejaVu Sans Mono',monospace" font-size="16">
<title id="t">Hey, I'm Fanisus. I force electrons to do math. Snow falls around a terminal and a snowman.</title>
<defs>
<linearGradient id="sky" x2="0" y2="1"><stop stop-color="#1b0a18"/><stop offset=".55" stop-color="#5c1a2b"/><stop offset="1" stop-color="#cf776f"/></linearGradient>
<linearGradient id="snow" x2="0" y2="1"><stop stop-color="#fff"/><stop offset="1" stop-color="#efc9cb"/></linearGradient>
<radialGradient id="ball" cx=".38" cy=".3" r=".8"><stop stop-color="#fff"/><stop offset=".55" stop-color="#fdf1f0"/><stop offset="1" stop-color="#e3b3b6"/></radialGradient>
<clipPath id="card"><rect width="846" height="640" rx="12"/></clipPath>
<g id="flake" fill="none" stroke="#fff" stroke-width="1.3" stroke-linecap="round"><g id="arm"><path d="M0 0V-10M0-4.5l-2.8-2.6M0-4.5l2.8-2.6M0-7.6l-1.8-1.7M0-7.6l1.8-1.7"/></g><use href="#arm" transform="rotate(60)"/><use href="#arm" transform="rotate(120)"/><use href="#arm" transform="rotate(180)"/><use href="#arm" transform="rotate(240)"/><use href="#arm" transform="rotate(300)"/></g>
</defs>
<style>
.s{animation:show .01s linear both}
.t{transform-box:fill-box;transform-origin:left}
.fall{animation:fall linear infinite}
.sway{animation:sway ease-in-out infinite alternate}
.spin{animation:spin linear infinite}
.pile{animation:pile 40s ease-out both;transform-box:fill-box;transform-origin:bottom}
.wave{animation:wave 1.3s ease-in-out infinite alternate}
.blink{animation:blink 4.500s linear infinite;transform-box:fill-box;transform-origin:center}
@keyframes show{from{opacity:0}to{opacity:1}}
@keyframes type{from{transform:scaleX(0)}to{transform:scaleX(1)}}
@keyframes fall{from{transform:translateY(-20px)}to{transform:translateY(660px)}}
@keyframes sway{from{transform:translateX(-14px)}to{transform:translateX(14px)}}
@keyframes spin{to{transform:rotate(360deg)}}
@keyframes pile{from{transform:scaleY(.35)}to{transform:scaleY(1)}}
@keyframes wave{from{transform:rotate(-8deg)}to{transform:rotate(16deg)}}
@keyframes blink{0%,94%,100%{transform:scaleY(1)}97%{transform:scaleY(.1)}}
@media (prefers-reduced-motion:reduce){.s,.t,.pile{animation:none!important}.fall,.sway,.spin,.wave,.blink{animation-play-state:paused!important}}
</style>
<g clip-path="url(#card)">
<rect width="846" height="640" fill="url(#sky)"/>
"##;

const HILLS: &str = r##"<path d="M0 470Q140 400 300 450 470 500 620 430 740 390 846 440V640H0z" fill="#c98a8c"/><path d="M0 540Q120 480 280 520 480 560 640 500 760 470 846 510V640H0z" fill="#e6bcbc"/>
"##;

/// Its origin is where it stands.
const SNOWMAN: &str = r##"<g transform="translate(752 612)">
<ellipse cx="4" cy="-4" rx="66" ry="10" fill="#c98a8c" opacity=".45"/>
<path d="M-34-112q-22-8-34-30m8 13-13 2m9-10 1-13" fill="none" stroke="#5b3a2c" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
<g class="wave" style="transform-origin:34px -112px"><path d="M34-112q20-10 30-36m-6 13 13-2m-9-8-4-12" fill="none" stroke="#5b3a2c" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></g>
<circle cy="-46" r="52" fill="url(#ball)"/><circle cy="-112" r="39" fill="url(#ball)"/><circle cy="-166" r="29" fill="url(#ball)"/>
<g fill="#2a1519"><circle cy="-118" r="3.600"/><circle cy="-102" r="3.600"/><circle cy="-62" r="4"/></g>
<path d="M10-138q16 14 12 44l-15-1q2-22-9-36z" fill="#8c0a08"/><path d="M-28-148q28 15 56 0l3 12q-31 17-62 0z" fill="#c8171a"/><path d="M8-93l-2 6m6-6-1 6m6-6v6" stroke="#8c0a08" stroke-width="2" stroke-linecap="round"/>
<g class="blink"><circle cx="-10" cy="-172" r="3.800" fill="#2a1519"/><circle cx="10" cy="-172" r="3.800" fill="#2a1519"/></g>
<path d="M-1-168q-14 1-25 7 12 4 26 0z" fill="#f08a3c"/><path d="M-8-153q9 6 18-2" fill="none" stroke="#2a1519" stroke-width="2.500" stroke-linecap="round"/><circle cx="17" cy="-161" r="4.500" fill="#f5a9a4" opacity=".7"/>
<g transform="rotate(7 0 -190)"><path d="M-20-190l-3-36q23-7 46 0l-3 36z" fill="#241318"/><path d="M-21-200q21 6 42 0l-1 10q-20 6-40 0z" fill="#c8171a"/><rect x="-33" y="-193" width="66" height="7" rx="3.500" fill="#241318"/><path d="M-23-226q23-14 46 0-10 5-23 4t-23-4zM-32-193q14-7 24-3 14 5 40 2l-1 3h-62z" fill="#fff"/></g>
</g>
"##;

const TERMINAL_WINDOW: &str = r##"<g transform="translate(40 92)"><rect x="-1" y="5" width="622" height="452" rx="11" fill="#1a050c" opacity=".35"/><rect x=".5" y=".5" width="619" height="459" rx="10" fill="#140a0f" fill-opacity=".88" stroke="#f0b3ae" stroke-opacity=".45"/><path d="M.5 38.500H619.500" stroke="#f0b3ae" stroke-opacity=".3"/><text x="310" y="25" fill="#ab9190" font-size="13" text-anchor="middle">fanisus: ~/dev</text>
<g transform="translate(0 8)">
"##;

const PILE: &str = r##"<path class="pile" d="M32 98Q30 86 46 84 62 74 92 79 120 70 150 78 190 72 222 80 262 68 300 77 340 73 372 80 410 66 452 76 492 71 520 79 560 69 596 77 640 72 656 84 672 88 668 98 660 106 652 98 640 95 634 102 626 108 618 98 540 94 470 98 462 104 454 98 330 94 250 98 242 107 233 98 140 95 72 98 64 106 56 98 48 95 44 101 36 106 32 98z" fill="url(#snow)"/>
"##;

const FRONT_SNOW: &str = r##"<path d="M0 560Q60 540 130 553 230 566 330 552 450 538 560 545 640 536 690 578 750 608 846 588V640H0z" fill="url(#snow)"/><path d="M0 598Q120 574 260 594 420 616 580 604 720 596 846 616V640H0z" fill="#fff" opacity=".75"/>
"##;

pub fn render(repos: &[Repo], contributions: u64) -> String {
    // Fixed seed: the scene only changes when the data does.
    let mut rng = Rng::new(2412);
    let mut svg = String::from(HEAD);
    svg.push_str(HILLS);
    dots(&mut svg, &mut rng, 70, (0.8, 1.7), (15.0, 24.0), 0.6);
    dots(&mut svg, &mut rng, 55, (1.8, 3.2), (9.0, 14.0), 0.85);

    svg.push_str(TERMINAL_WINDOW);
    terminal::session(&mut svg, "-F snow", repos, contributions);
    svg.push_str("</g>\n</g>\n");
    svg.push_str(PILE);

    svg.push_str(FRONT_SNOW);
    svg.push_str(SNOWMAN);
    crystals(&mut svg, &mut rng);
    dots(&mut svg, &mut rng, 16, (2.4, 3.8), (6.5, 9.0), 0.9);
    svg.push_str("</g>\n</svg>\n");
    svg
}

/// Round flakes. The negative delay starts each one partway down.
fn dots(svg: &mut String, rng: &mut Rng, count: u32, size: (f32, f32), time: (f32, f32), opacity: f32) {
    write!(svg, r##"<g fill="#fff" opacity="{opacity}">"##).unwrap();
    for _ in 0..count {
        let (x, r) = (rng.range(0.0, WIDTH), rng.range(size.0, size.1));
        falling(svg, rng, time, &format!(r#"<circle cx="{x:.0}" r="{r:.1}"/>"#));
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
