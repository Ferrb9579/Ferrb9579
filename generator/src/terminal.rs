//! The animated terminal at the top of the profile.

use crate::Repo;
use std::fmt::Write;

const LEFT: f32 = 30.0;
/// Every character is pinned to this width, so any monospace font lines up.
const CHAR: f32 = 9.6;

const TEXT: &str = "#f6e9e8";
const DIM: &str = "#ab9190";
const CRIMSON: &str = "#f5403a";
const GREEN: &str = "#a9c77d";
const RED: &str = "#d98a88";

const HEAD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 452" width="720" height="452" role="img" aria-labelledby="t" font-family="ui-monospace,SFMono-Regular,'Cascadia Code',Consolas,Menlo,'DejaVu Sans Mono',monospace" font-size="16">
<title id="t">Hey, I'm Fanisus. I force electrons to do math.</title>
<style>
.s{animation:show .01s linear both}
.t{transform-box:fill-box;transform-origin:left}
@keyframes show{from{opacity:0}to{opacity:1}}
@keyframes type{from{transform:scaleX(0)}to{transform:scaleX(1)}}
@media (prefers-reduced-motion:reduce){.s,.t{animation:none!important}}
</style>
<rect x=".5" y=".5" width="719" height="451" rx="10" fill="#140c0d" stroke="#40242a"/>
<path d="M.5 38.5H719.5" stroke="#40242a"/>
<text x="360" y="25" fill="#ab9190" font-size="13" text-anchor="middle">fanisus: ~/dev</text>
"##;

const GREETING: &str = r##"<g class="s" style="animation-delay:7.2s"><text x="30" y="388" fill="#f5403a" font-size="38" font-weight="700">Hey, I'm Fanisus.</text><text x="30" y="421" fill="#f6e9e8" font-size="18">I force electrons to do math.</text></g>
"##;

pub fn render(repos: &[Repo], contributions: u64) -> String {
    let mut svg = String::from(HEAD);
    session(&mut svg, "-p fanisus", repos, contributions);
    svg.push_str("</svg>\n");
    svg
}

/// Everything typed and printed inside the window. `flags` end the cargo command.
pub fn session(svg: &mut String, flags: &str, repos: &[Repo], contributions: u64) {
    let typo = format!("cagro run --relase {flags}");
    typed(svg, 1, 72, &typo, 0.6, 1.5);
    line(svg, 97, 2.3, &[("cagro: command not found", RED)]);
    typed(svg, 2, 131, "fak", 3.1, 0.4);
    line(svg, 156, 4.0, &[(&format!("- {typo}"), RED)]);
    line(
        svg,
        179,
        4.15,
        &[(&format!("+ cargo run --release {flags}"), GREEN)],
    );
    line(
        svg,
        204,
        4.3,
        &[("Press Enter to run it or Ctrl+C to cancel", DIM)],
    );

    let (mut y, mut at) = (240, 5.3);
    for repo in repos {
        let name: String = repo.name.chars().take(28).collect();
        let pushed = format!(" (pushed {})", short_date(&repo.pushed_at));
        line(
            svg,
            y,
            at,
            &[("   Compiling ", GREEN), (&name, TEXT), (&pushed, DIM)],
        );
        y += 23;
        at += 0.35;
    }
    let total = format!("{} contributions this past year", thousands(contributions));
    line(svg, y, 6.5, &[("    Finished ", GREEN), (&total, TEXT)]);
    line(
        svg,
        y + 23,
        6.75,
        &[("     Running ", GREEN), ("`fanisus`", TEXT)],
    );
    svg.push_str(GREETING);
}

fn line(svg: &mut String, y: u32, at: f32, parts: &[(&str, &str)]) {
    write!(svg, r#"<g class="s" style="animation-delay:{at:.2}s">"#).unwrap();
    let mut x = LEFT;
    for (text, color) in parts {
        x += run(svg, x, y, text, color);
    }
    svg.push_str("</g>\n");
}

/// A prompt whose command is revealed one character at a time.
fn typed(svg: &mut String, id: u32, y: u32, command: &str, at: f32, seconds: f32) {
    line(svg, y, at - 0.35, &[("❯", CRIMSON)]);
    let (x, top) = (LEFT + 2.0 * CHAR, y - 16);
    let steps = command.chars().count();
    let width = steps as f32 * CHAR + 1.0;
    write!(
        svg,
        r#"<clipPath id="c{id}"><rect class="t" x="{x}" y="{top}" width="{width:.1}" height="22" style="animation:type {seconds}s steps({steps}) {at}s both"/></clipPath><g clip-path="url(#c{id})">"#
    )
    .unwrap();
    run(svg, x, y, command, TEXT);
    svg.push_str("</g>\n");
}

fn run(svg: &mut String, x: f32, y: u32, text: &str, color: &str) -> f32 {
    let width = text.chars().count() as f32 * CHAR;
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    write!(
        svg,
        r#"<text x="{x:.1}" y="{y}" fill="{color}" textLength="{width:.1}" xml:space="preserve">{text}</text>"#
    )
    .unwrap();
    width
}

/// `2026-12-24T05:20:29Z` becomes `Dec 24`.
fn short_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let field = |range| iso.get(range).and_then(|s: &str| s.parse::<usize>().ok());
    match (field(5..7), field(8..10)) {
        (Some(month @ 1..=12), Some(day)) => format!("{} {day}", MONTHS[month - 1]),
        _ => iso.to_owned(),
    }
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates_and_counts() {
        assert_eq!(short_date("2026-12-04T05:20:29Z"), "Dec 4");
        assert_eq!(short_date("soon"), "soon");
        assert_eq!(thousands(12), "12");
        assert_eq!(thousands(9452), "9,452");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}
