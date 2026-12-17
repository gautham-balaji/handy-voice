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
//! Session control (only when `Config::enable_control` is set):
//!   "stop listening" as the whole utterance, or trailing after a sentence
//!   break or comma  -> control = Some(StopListening), phrase removed.
//!   Mid-sentence ("I will stop listening to it") is plain text.
//!
//! When no command fires, the input is returned exactly as given (whitespace
//! included) and `Output::changed` is false.
//!
//! Session mode pastes one utterance after another; `utterance_separator`
//! says what goes between them.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub text: String,
    pub submit: bool,
    /// True if any rule fired (new line, new paragraph, bullet point, send or
    /// a control phrase). When false, `text` is the input unchanged.
    pub changed: bool,
    /// A session command recognized in the utterance. Its phrase is removed
    /// from `text` and must never be pasted. Always `None` unless
    /// `Config::enable_control` is set.
    pub control: Option<Control>,
}

/// Session commands: they steer the dictation session, never pasted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// End the hands-free session ("stop listening").
    StopListening,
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
    /// Master switch for formatting commands AND send. Off: only control
    /// phrases are checked (session mode with voice formatting turned off).
    pub enable_formatting: bool,
    /// Check for session control phrases. Off by default, so plain dictation
    /// keeps "stop listening" as text.
    pub enable_control: bool,
    /// Phrases that end a session (same boundary rule as "send it").
    pub stop_listening: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            send_single: vec!["send".into()],
            send_multi: vec!["send it".into(), "send message".into(), "send that".into()],
            strip_bullet_period: true,
            bullet_marker: "- ".into(),
            enable_send: true,
            enable_formatting: true,
            enable_control: false,
            stop_listening: vec!["stop listening".into()],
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

/// What to paste before `next` when it follows `prev` in a hands-free
/// session. `prev` is the text pasted since the last submit ("" at the start of
/// a session or right after one). Returns one space between utterances, except:
/// nothing at the start, around an existing newline or space, or when `next`
/// is empty; a newline when `next` starts a bullet item, so the item gets its
/// own line as it would inside one utterance.
pub fn utterance_separator(prev: &str, next: &str, cfg: &Config) -> &'static str {
    if prev.is_empty() || next.is_empty() || prev.ends_with('\n') {
        return "";
    }
    if !cfg.bullet_marker.is_empty() && next.starts_with(cfg.bullet_marker.as_str()) {
        return "\n";
    }
    if prev.ends_with(char::is_whitespace) || next.starts_with(char::is_whitespace) {
        return "";
    }
    " "
}

pub fn process(input: &str, cfg: &Config) -> Output {
    let (rest, control) = if cfg.enable_control {
        split_control(input.trim(), cfg)
    } else {
        (input.trim().to_string(), None)
    };
    let (body, submit) = if cfg.enable_formatting && cfg.enable_send {
        split_send(&rest, cfg)
    } else {
        (rest, false)
    };
    let (text, formatted) = if cfg.enable_formatting {
        format_body(&body, cfg)
    } else {
        (body, false)
    };
    if !submit && !formatted && control.is_none() {
        // No rule fired: leave the text exactly as given, whitespace included.
        return Output {
            text: input.to_string(),
            submit: false,
            changed: false,
            control: None,
        };
    }
    Output {
        text,
        submit,
        changed: true,
        control,
    }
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
        if phrase_boundary_ok(before, comma_ok) {
            return (body_before(before), true);
        }
    }
    (s.to_string(), false)
}

/// Whether a command phrase that follows `before` starts its own sentence
/// (or clause, when `comma_ok`), rather than ending normal speech.
fn phrase_boundary_ok(before: &str, comma_ok: bool) -> bool {
    if before.trim().is_empty() || before.ends_with('\n') {
        true
    } else if !before.ends_with(char::is_whitespace) {
        false // glued to the previous word, e.g. "resend"
    } else {
        match before.trim_end().chars().last() {
            Some('.') | Some('!') | Some('?') => true,
            Some(',') | Some(';') => comma_ok,
            _ => false,
        }
    }
}

/// The text before a removed trailing command, without the clause separator.
fn body_before(before: &str) -> String {
    before
        .trim_end()
        .trim_end_matches(|c| c == ',' || c == ';')
        .to_string()
}

/// A trailing session-control phrase: the whole utterance, or after a
/// sentence break or comma. Returns the text before it and the control.
fn split_control(s: &str, cfg: &Config) -> (String, Option<Control>) {
    let trimmed = s.trim_end_matches(|c: char| c.is_whitespace() || ".!?,;:".contains(c));
    let lower = trimmed.to_ascii_lowercase();
    for p in &cfg.stop_listening {
        let p_lower = p.to_ascii_lowercase();
        if p_lower.is_empty() || !lower.ends_with(&p_lower) {
            continue;
        }
        let before = &trimmed[..lower.len() - p_lower.len()];
        if phrase_boundary_ok(before, true) {
            return (body_before(before), Some(Control::StopListening));
        }
    }
    (s.to_string(), None)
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
