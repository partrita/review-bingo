use std::io::{self, Read};
use std::process::ExitCode;

const CLASSIC: &[&str] = &[
    "Nit: rename this variable",
    "Could this be a helper function?",
    "Consider adding error handling here",
    "Add a comment explaining why",
    "What if this is null?",
    "Use const instead of let",
    "This is O(n^2), can we optimize?",
    "Please add a unit test",
    "Magic number — extract a constant",
    "Why not use a map here?",
    "LGTM, but one small thing",
    "Unnecessary re-render",
    "Missing changelog entry",
    "Should we handle timeout?",
    "Inline this instead",
    "Prefer early return",
    "Formatting: run the formatter",
    "Is this thread-safe?",
    "Dead code?",
    "Follow-up PR?",
    "Typo: 'recieve'",
    "Consider a type alias",
    "Add docs to this public fn",
    "Hardcoded path",
    "Return Result instead of unwrap",
    "Can we avoid cloning here?",
    "Should this be async?",
    "Check for empty input",
    "Move this to a separate module",
    "Use `?` instead of match",
    "Missing edge case test",
    "Cargo clippy warns here",
    "Avoid global mutable state",
    "Log the error before returning",
    "Use a more descriptive name",
];

const AI: &[&str] = &[
    "Great question! Let's break this down",
    "I hope this helps! Let me know if you need anything else",
    "Consider using a more robust approach",
    "This could introduce a subtle race condition",
    "You're absolutely right!",
    "Let's add comprehensive error handling",
    "Here's a refactored version for better readability",
    "Note: this assumes X is always true",
    "Best practice would be to extract a utility",
    "I've updated the implementation to address this",
    "Potential memory leak in the hot path",
    "Should we add a fallback for older versions?",
    "This violates the single responsibility principle",
    "We should validate input at the boundary",
    "Adding a TODO for future improvement",
    "Consider caching this result",
    "Could be simplified with a one-liner",
    "Let's make this configurable",
    "Tests pass locally, but let's double-check CI",
    "The diff looks clean overall",
    "Might want to guard against overflow",
    "I'd recommend a typed error here",
    "This is a good start, but...",
    "Have you considered edge case Y?",
    "Let me know if you'd like me to implement this",
    "For maintainability, split this into two functions",
    "This pattern is deprecated in the latest version",
    "We need stronger invariants here",
    "One minor nit before we merge",
    "Approved with minor suggestions",
    "Security note: sanitize this input",
    "Let's document the assumptions",
    "Could this be a breaking change?",
    "Adding a regression test for this",
    "I've made the requested changes",
    "TL;DR: looks good to me",
];

const CENTER: &str = "FREE SPACE (ship it)";
const SIZE: usize = 5;
const CELL_WIDTH: usize = 22;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Style {
    #[default]
    Classic,
    Ai,
}

fn usage() -> &'static str {
    "review-bingo — generate a bingo card of cliché code review comments\n\
     \n\
     Usage: review-bingo [OPTIONS]\n\
     \n\
     Options:\n\
       --style <classic|ai>  Phrase deck (default: classic)\n\
       --seed <N>            Deterministic card (u64)\n\
       --markdown            Print a GitHub-flavored markdown table\n\
       --list                List all phrases in the deck\n\
       --check               Read review text from stdin and mark a BINGO\n\
       -h, --help            Show this help"
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Err(usage().to_string()),
            "--style" => {
                let value = args.get(i + 1).ok_or("--style needs a value")?;
                opts.style = match value.as_str() {
                    "classic" => Style::Classic,
                    "ai" => Style::Ai,
                    other => return Err(format!("unknown style: {other}")),
                };
                i += 2;
            }
            "--seed" => {
                let value = args.get(i + 1).ok_or("--seed needs a value")?;
                opts.seed = Some(value.parse().map_err(|_| "seed must be a u64")?);
                i += 2;
            }
            "--markdown" => {
                opts.markdown = true;
                i += 1;
            }
            "--list" => {
                opts.list = true;
                i += 1;
            }
            "--check" => {
                opts.check = true;
                i += 1;
            }
            other => return Err(format!("unknown option: {other}\n\n{}", usage())),
        }
    }
    Ok(opts)
}

#[derive(Default)]
struct Options {
    style: Style,
    seed: Option<u64>,
    markdown: bool,
    list: bool,
    check: bool,
}

fn deck(style: Style) -> &'static [&'static str] {
    match style {
        Style::Classic => CLASSIC,
        Style::Ai => AI,
    }
}

fn rng(seed: u64) -> impl FnMut() -> u64 {
    let mut state = seed;
    move || {
        // SplitMix64: small, deterministic, good enough for shuffling a deck.
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn card<'a>(phrases: &[&'a str], seed: u64) -> Vec<&'a str> {
    let mut pool = phrases.to_vec();
    let mut next = rng(seed);
    for i in (1..pool.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        pool.swap(i, j);
    }
    let mut out: Vec<&str> = pool.into_iter().take(SIZE * SIZE - 1).collect();
    out.insert(SIZE * SIZE / 2, CENTER);
    out
}

fn marked(cell: &str, text: &str) -> bool {
    cell == CENTER || text.to_lowercase().contains(&cell.to_lowercase())
}

fn has_bingo(hits: &[bool]) -> bool {
    let cell = |r: usize, c: usize| hits[r * SIZE + c];
    (0..SIZE).any(|i| (0..SIZE).all(|j| cell(i, j) || cell(j, i)))
        || (0..SIZE).all(|i| cell(i, i))
        || (0..SIZE).all(|i| cell(i, SIZE - 1 - i))
}

fn border(left: char, fill: char, mid: char, right: char) -> String {
    let mut line = String::from(left);
    for c in 0..SIZE {
        for _ in 0..CELL_WIDTH + 2 {
            line.push(fill);
        }
        line.push(if c + 1 < SIZE { mid } else { right });
    }
    line.push('\n');
    line
}

fn wrap(text: &str, width: usize) -> [String; 2] {
    let mut lines = [String::new(), String::new()];
    for word in text.split_whitespace() {
        let target = if lines[0].len() + word.len() < width {
            0
        } else {
            1
        };
        if !lines[target].is_empty() {
            lines[target].push(' ');
        }
        lines[target].push_str(word);
    }
    lines
}

fn render(cells: &[&str], hits: Option<&[bool]>, markdown: bool) -> String {
    if markdown {
        let mut out = String::from("|");
        for _ in 0..SIZE {
            out.push_str(" :---: |");
        }
        out.push('\n');
        for r in 0..SIZE {
            out.push('|');
            for c in 0..SIZE {
                let idx = r * SIZE + c;
                let hit = hits.is_some_and(|h| h[idx]);
                let mark = if hit { "✅ " } else { "" };
                out.push_str(&format!(" {mark}**{}** |", cells[idx]));
            }
            out.push('\n');
        }
        return out;
    }

    let mut out = border('╔', '═', '╦', '╗');
    for r in 0..SIZE {
        for line_no in 0..2 {
            out.push('║');
            for c in 0..SIZE {
                let idx = r * SIZE + c;
                let lines = wrap(cells[idx], CELL_WIDTH);
                let text = &lines[line_no];
                let hit = hits.is_some_and(|h| h[idx]);
                if line_no == 0 && hit {
                    out.push_str(&format!(
                        " \x1b[32m✓\x1b[0m{text:<width$} ║",
                        width = CELL_WIDTH - 1
                    ));
                } else {
                    out.push_str(&format!(" {text:<width$} ║", width = CELL_WIDTH));
                }
            }
            out.push('\n');
        }
        out.push_str(&if r + 1 < SIZE {
            border('╠', '═', '╬', '╣')
        } else {
            border('╚', '═', '╩', '╝')
        });
    }
    out
}

fn run(opts: Options) -> Result<String, String> {
    let phrases = deck(opts.style);
    if opts.list {
        return Ok(phrases
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join("\n"));
    }

    let seed = opts.seed.unwrap_or_else(|| {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(42)
    });
    let cells = card(phrases, seed);
    let mut out = render(&cells, None, opts.markdown);

    if opts.check {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("failed to read stdin: {e}"))?;
        let hits: Vec<bool> = cells.iter().map(|c| marked(c, &text)).collect();
        out = render(&cells, Some(&hits), opts.markdown);
        out.push_str(if has_bingo(&hits) {
            "\n🎉 BINGO! Someone earned a free \"LGTM\".\n"
        } else {
            "\nNo bingo yet. Ask for one more nitpick.\n"
        });
    } else if !opts.markdown {
        out.push_str(&format!(
            "\nseed: {seed}  •  --seed {seed} to replay this card\n"
        ));
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args).and_then(run) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("{msg}");
            if msg.contains("Usage:") {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_has_25_cells_and_free_center() {
        let cells = card(CLASSIC, 7);
        assert_eq!(cells.len(), 25);
        assert_eq!(cells[12], CENTER);
        assert_eq!(cells.iter().filter(|c| *c == &CENTER).count(), 1);
    }

    #[test]
    fn same_seed_same_card() {
        assert_eq!(card(AI, 123), card(AI, 123));
        assert_ne!(card(AI, 123), card(AI, 124));
    }

    #[test]
    fn bingo_detects_rows_columns_and_diagonals() {
        let mut hits = vec![false; 25];
        assert!(!has_bingo(&hits));
        for c in 0..SIZE {
            hits[2 * SIZE + c] = true;
        }
        assert!(has_bingo(&hits));
        hits = vec![false; 25];
        for i in 0..SIZE {
            hits[i * SIZE + i] = true;
        }
        assert!(has_bingo(&hits));
    }

    #[test]
    fn check_marks_free_space_and_matching_phrase() {
        let cells = card(CLASSIC, 1);
        let text = cells[0].to_string();
        let hits: Vec<bool> = cells.iter().map(|c| marked(c, &text)).collect();
        assert!(hits[0]);
        assert!(hits[12]);
        assert!(!hits[1]);
    }
}
