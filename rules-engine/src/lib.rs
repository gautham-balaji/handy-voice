//! voice-rules: deterministic rules that turn a raw dictation transcript into
//! formatted text plus an optional "submit" flag. No dependencies, no I/O.
//!
//! Spoken commands (case-insensitive, whole words):
//!   "new line"        -> newline
//!   "new paragraph"   -> blank line
//!   "bullet point"    -> starts a "- " list item on its own line
//!   trailing "send it" / "send message" (after a sentence break or comma)
//!   or a final sentence that is just "send"  -> submit = true, phrase removed
//!
//! A command word in the middle of normal speech ("I will send it.") is NOT a
//! send command: the phrase must start a new sentence/clause.
//!
//! When no command fires, the input is returned exactly as given (whitespace
//! included) and `Output::changed` is false.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub text: String,
    pub submit: bool,
    /// True if any rule fired (new line, new paragraph, bullet point or send).
    /// When false, `text` is the input unchanged.
    pub changed: bool,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Phrases that count only as their own final sentence (e.g. "send").
    pub send_single: Vec<String>,
    /// Phrases allowed after a sentence break OR a comma (e.g. "send it").
    pub send_multi: Vec<String>,
    /// Remove one trailing "." from each bullet line.
    pub strip_bullet_period: bool,
    pub bullet_marker: String,
    /// Master switch for the send command.
    pub enable_send: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            send_single: vec!["send".into()],
            send_multi: vec!["send it".into(), "send message".into(), "send that".into()],
            strip_bullet_period: true,
            bullet_marker: "- ".into(),
            enable_send: true,
        }
    }
}

#[derive(Clone, Copy)]
enum Cmd {
    Line,
    Para,
    Bullet,
}

const COMMANDS: &[(&str, Cmd)] = &[
    ("new paragraph", Cmd::Para),
    ("new line", Cmd::Line),
    ("newline", Cmd::Line),
    ("bullet point", Cmd::Bullet),
];

pub fn process(input: &str, cfg: &Config) -> Output {
    let (body, submit) = if cfg.enable_send {
        split_send(input.trim(), cfg)
    } else {
        (input.trim().to_string(), false)
    };
    let (text, formatted) = format_body(&body, cfg);
    if !submit && !formatted {
        // No rule fired: leave the text exactly as given, whitespace included.
        return Output { text: input.to_string(), submit: false, changed: false };
    }
    Output { text, submit, changed: true }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\''
}

fn split_send(s: &str, cfg: &Config) -> (String, bool) {
    let trimmed = s.trim_end_matches(|c: char| c.is_whitespace() || ".!?,;:".contains(c));
    let lower = trimmed.to_ascii_lowercase();

    let mut phrases: Vec<(&str, bool)> = Vec::new();
    for p in &cfg.send_multi {
        phrases.push((p.as_str(), true));
    }
    for p in &cfg.send_single {
        phrases.push((p.as_str(), false));
    }
    phrases.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));

    for (p, comma_ok) in phrases {
        let p_lower = p.to_ascii_lowercase();
        if p_lower.is_empty() || !lower.ends_with(&p_lower) {
            continue;
        }
        let start = lower.len() - p_lower.len();
        let before = &trimmed[..start];
        let boundary_ok = if before.trim().is_empty() || before.ends_with('\n') {
            true
        } else if !before.ends_with(char::is_whitespace) {
            false // glued to the previous word, e.g. "resend"
        } else {
            match before.trim_end().chars().last() {
                Some('.') | Some('!') | Some('?') => true,
                Some(',') | Some(';') => comma_ok,
                _ => false,
            }
        };
        if boundary_ok {
            let body = before
                .trim_end()
                .trim_end_matches(|c| c == ',' || c == ';')
                .to_string();
            return (body, true);
        }
    }
    (s.to_string(), false)
}

fn match_cmd(lower: &str, i: usize) -> Option<(usize, Cmd)> {
    // word boundary before
    if i > 0 {
        let prev = lower[..i].chars().last().unwrap();
        if is_word_char(prev) {
            return None;
        }
    }
    for (phrase, cmd) in COMMANDS {
        if lower[i..].starts_with(phrase) {
            let end = i + phrase.len();
            let ok_after = lower[end..].chars().next().map_or(true, |c| !is_word_char(c));
            if ok_after {
                return Some((phrase.len(), *cmd));
            }
        }
    }
    None
}

/// Applies the formatting commands; the flag says whether any command fired.
fn format_body(body: &str, cfg: &Config) -> (String, bool) {
    let lower = body.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let mut cap_next = false;
    let mut fired = false;

    while i < body.len() {
        if let Some((len, cmd)) = match_cmd(&lower, i) {
            fired = true;
            // drop spoken-pause spaces and a stray comma/semicolon before the command
            while out.ends_with(|c: char| c == ' ' || c == '\t' || c == ',' || c == ';') {
                out.pop();
            }
            let ended_sentence = out.ends_with(|c: char| c == '.' || c == '!' || c == '?');
            // swallow punctuation/space right after the command
            let mut j = i + len;
            while let Some(c) = body[j..].chars().next() {
                if c == ' ' || c == '\t' || c == ',' || c == '.' || c == ';' || c == ':' {
                    j += c.len_utf8();
                } else {
                    break;
                }
            }
            match cmd {
                Cmd::Line => {
                    out.push('\n');
                    cap_next = ended_sentence;
                }
                Cmd::Para => {
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    if !out.is_empty() {
                        while !out.ends_with("\n\n") {
                            out.push('\n');
                        }
                    }
                    cap_next = true; // a new paragraph always starts a sentence
                }
                Cmd::Bullet => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&cfg.bullet_marker);
                    cap_next = false;
                }
            }
            i = j;
            continue;
        }
        let c = body[i..].chars().next().unwrap();
        if cap_next && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            cap_next = false;
        } else {
            if !c.is_whitespace() {
                cap_next = false;
            }
            out.push(c);
        }
        i += c.len_utf8();
    }

    let out = out.trim_end_matches(|c| c == ' ' || c == '\t').to_string();
    let out = if cfg.strip_bullet_period { strip_bullet_periods(&out, &cfg.bullet_marker) } else { out };
    (out.trim_start_matches(|c| c == ' ' || c == '\t').to_string(), fired)
}

fn strip_bullet_periods(s: &str, marker: &str) -> String {
    s.split('\n')
        .map(|line| {
            if line.starts_with(marker.trim_end()) && line.ends_with('.') && !line.ends_with("..") {
                &line[..line.len() - 1]
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
