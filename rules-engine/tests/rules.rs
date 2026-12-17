use voice_rules::{process, utterance_separator, Config};

fn t(input: &str) -> (String, bool) {
    let o = process(input, &Config::default());
    (o.text, o.submit)
}
fn ok(input: &str, text: &str, submit: bool) {
    assert_eq!(t(input), (text.to_string(), submit), "input: {input:?}");
}

#[test] fn plain_text_untouched() { ok("Hello there, how are you?", "Hello there, how are you?", false); }
#[test] fn empty_input() {
    ok("", "", false);
    // No rule fired, so whitespace-only input is returned unchanged (was trimmed to "").
    ok("   \n", "   \n", false);
}

// ---- new line / paragraph
#[test] fn new_line_basic() { ok("Hello. New line. How are you?", "Hello.\nHow are you?", false); }
#[test] fn new_line_with_commas() { ok("Hello, new line, how are you", "Hello\nhow are you", false); }
#[test] fn new_line_capitalizes_after_sentence() { ok("Done. new line thanks", "Done.\nThanks", false); }
#[test] fn new_line_at_end_kept() { ok("Hello new line", "Hello\n", false); }
#[test] fn new_paragraph() { ok("First part. New paragraph. Second part.", "First part.\n\nSecond part.", false); }
#[test] fn paragraph_always_capitalizes() { ok("Hi Priya, new paragraph, the meeting", "Hi Priya\n\nThe meeting", false); }
#[test] fn newline_one_word() { ok("a newline b", "a\nb", false); }
#[test] fn not_inside_words() { ok("I will renew linearly", "I will renew linearly", false); }
#[test] fn case_insensitive() { ok("One NEW LINE two", "One\ntwo", false); }

// ---- bullets
#[test] fn bullets_basic() {
    ok("Groceries. Bullet point, milk. Bullet point, eggs. Bullet point, bread.",
       "Groceries.\n- milk\n- eggs\n- bread", false);
}
#[test] fn bullets_at_start() { ok("Bullet point milk. Bullet point eggs.", "- milk\n- eggs", false); }
#[test] fn bullet_keeps_question_mark() { ok("Bullet point, why?", "- why?", false); }
#[test] fn bullet_then_paragraph() {
    ok("Bullet point one. Bullet point two. New paragraph. Done.", "- one\n- two\n\nDone.", false);
}

// ---- send
#[test] fn send_final_sentence() { ok("Sounds good. Send.", "Sounds good.", true); }
#[test] fn send_alone() { ok("Send.", "", true); ok("send", "", true); }
#[test] fn send_it_after_comma() { ok("Sounds good, send it.", "Sounds good", true); }
#[test] fn send_message_phrase() { ok("On my way. Send message.", "On my way.", true); }
#[test] fn send_it_alone() { ok("Send it", "", true); }
#[test] fn mid_sentence_send_is_not_a_command() {
    ok("I will send it.", "I will send it.", false);
    ok("Please send the report.", "Please send the report.", false);
    ok("I need to send", "I need to send", false);
}
#[test] fn glued_word_not_a_command() { ok("Please resend", "Please resend", false); }
#[test] fn send_with_formatting() {
    ok("Hi team. New line. Meeting at five. Send.", "Hi team.\nMeeting at five.", true);
}
#[test] fn send_disabled_by_flag() {
    let mut c = Config::default(); c.enable_send = false;
    let o = process("Sounds good. Send.", &c);
    assert_eq!((o.text.as_str(), o.submit), ("Sounds good. Send.", false));
}
#[test] fn unicode_safe() { ok("Café new line ünï. Send.", "Café\nünï.", true); }


// ---- changed flag / untouched when no rule fired
fn changed(input: &str) -> bool { process(input, &Config::default()).changed }

#[test] fn unchanged_keeps_surrounding_spaces() {
    ok("  Hello there.  ", "  Hello there.  ", false);
    ok("\tindented", "\tindented", false);
    assert!(!changed("  Hello there.  "));
}
#[test] fn unchanged_keeps_trailing_newline() {
    ok("Hello there.\n", "Hello there.\n", false);
    ok("Hello there.\r\n", "Hello there.\r\n", false);
    assert!(!changed("Hello there.\n"));
}
#[test] fn changed_false_when_no_rule_fired() {
    assert!(!changed(""));
    assert!(!changed("Hello there, how are you?"));
    assert!(!changed("I will send it."));
    assert!(!changed("Please resend"));
    assert!(!changed("I will renew linearly"));
}
#[test] fn changed_true_when_a_rule_fired() {
    assert!(changed("Hello. New line. How are you?"));
    assert!(changed("First part. New paragraph. Second part."));
    assert!(changed("Bullet point milk."));
    assert!(changed("Sounds good. Send."));
    assert!(changed("Hi team. New line. Meeting at five. Send."));
}
#[test] fn changed_text_is_still_trimmed() {
    ok("  Hello new line world  ", "Hello\nworld", false);
    ok("  Sounds good. Send.\n", "Sounds good.", true);
}
#[test] fn send_only_input() {
    for input in ["Send.", "send", " Send it. ", "Send message\n"] {
        let o = process(input, &Config::default());
        assert_eq!((o.text.as_str(), o.submit, o.changed), ("", true, true), "input: {input:?}");
    }
}
#[test] fn send_disabled_leaves_text_untouched() {
    let c = Config { enable_send: false, ..Config::default() };
    let o = process(" Sounds good. Send. ", &c);
    assert_eq!((o.text.as_str(), o.submit, o.changed), (" Sounds good. Send. ", false, false));
}

// ---- session control ("stop listening"), only with enable_control
use voice_rules::Control;

fn session_cfg() -> Config { Config { enable_control: true, ..Config::default() } }
fn ctl(input: &str) -> (String, bool, bool, Option<Control>) {
    let o = process(input, &session_cfg());
    (o.text, o.submit, o.changed, o.control)
}
const STOP: Option<Control> = Some(Control::StopListening);

#[test] fn stop_listening_alone() {
    for input in ["Stop listening.", "stop listening", "  Stop listening!  ", "Stop listening\n"] {
        assert_eq!(ctl(input), (String::new(), false, true, STOP), "input: {input:?}");
    }
}
#[test] fn stop_listening_trailing_after_sentence() {
    assert_eq!(ctl("Thanks. Stop listening."), ("Thanks.".into(), false, true, STOP));
    assert_eq!(ctl("Thanks, stop listening."), ("Thanks".into(), false, true, STOP));
    assert_eq!(ctl("All done!\nStop listening"), ("All done!".into(), false, true, STOP));
}
#[test] fn stop_listening_mid_sentence_is_text() {
    for input in ["I will stop listening to it.", "I will stop listening.", "Please don't stop listening now"] {
        assert_eq!(ctl(input), (input.to_string(), false, false, None), "input: {input:?}");
    }
}
#[test] fn stop_listening_case_insensitive() {
    assert_eq!(ctl("STOP LISTENING"), (String::new(), false, true, STOP));
    assert_eq!(ctl("Thanks. sToP LiStEnInG."), ("Thanks.".into(), false, true, STOP));
}
#[test] fn stop_listening_with_send() {
    assert_eq!(ctl("Okay. Send. Stop listening."), ("Okay.".into(), true, true, STOP));
    assert_eq!(ctl("Sounds good, send it. Stop listening."), ("Sounds good".into(), true, true, STOP));
}
#[test] fn stop_listening_with_formatting() {
    assert_eq!(ctl("Hi. New line. Bye. Stop listening."), ("Hi.\nBye.".into(), false, true, STOP));
}
#[test] fn control_off_by_default_keeps_phrase_as_text() {
    let o = process("Thanks. Stop listening.", &Config::default());
    assert_eq!((o.text.as_str(), o.submit, o.changed, o.control), ("Thanks. Stop listening.", false, false, None));
    let o = process("Stop listening.", &Config::default());
    assert_eq!((o.text.as_str(), o.changed, o.control), ("Stop listening.", false, None));
}
#[test] fn control_only_when_formatting_off() {
    let c = Config { enable_formatting: false, ..session_cfg() };
    // Control still fires; formatting and send do not.
    let o = process("Hi new line there. Send. Stop listening.", &c);
    assert_eq!((o.text.as_str(), o.submit, o.changed, o.control), ("Hi new line there. Send.", false, true, STOP));
    // Nothing fired: the input comes back untouched, whitespace included.
    let o = process("  Hi new line there. Send.  ", &c);
    assert_eq!((o.text.as_str(), o.submit, o.changed, o.control), ("  Hi new line there. Send.  ", false, false, None));
}
#[test] fn control_enabled_keeps_unchanged_invariant() {
    for input in ["  Hello there.  ", "Hello there.\n", "I will send it.", ""] {
        assert_eq!(ctl(input), (input.to_string(), false, false, None), "input: {input:?}");
    }
    // Rules that fire without control still report changed and no control.
    assert_eq!(ctl("Sounds good. Send."), ("Sounds good.".into(), true, true, None));
    assert_eq!(ctl("a newline b"), ("a\nb".into(), false, true, None));
}
#[test] fn custom_stop_phrase() {
    let c = Config { stop_listening: vec!["end session".into()], ..session_cfg() };
    let o = process("Thanks. End session.", &c);
    assert_eq!((o.text.as_str(), o.control), ("Thanks.", STOP));
    let o = process("Thanks. Stop listening.", &c);
    assert_eq!((o.text.as_str(), o.control), ("Thanks. Stop listening.", None));
}

// Spacing between session utterances (owner decision 9).
fn sep(prev: &str, next: &str) -> &'static str { utterance_separator(prev, next, &Config::default()) }
#[test] fn separator_one_space_between_utterances() { assert_eq!(sep("Hello there.", "How are you?"), " "); }
#[test] fn separator_nothing_at_session_start() { assert_eq!(sep("", "Hello."), ""); }
#[test] fn separator_nothing_after_newline() {
    assert_eq!(sep("First line\n", "second"), "");
    assert_eq!(sep("Para.\n\n", "Next."), "");
}
#[test] fn separator_nothing_before_newline() { assert_eq!(sep("Hello.", "\nNext line"), ""); }
#[test] fn separator_bullet_starts_its_own_line() {
    assert_eq!(sep("Shopping list:", "- milk"), "\n");
    assert_eq!(sep("- milk", "- eggs"), "\n");
    assert_eq!(sep("Shopping list:\n", "- milk"), "");
}
#[test] fn separator_matches_engine_bullet_output() {
    // What the engine pastes for a spoken "bullet point" utterance.
    let next = process("bullet point eggs", &Config::default()).text;
    assert_eq!(sep("- milk", &next), "\n");
}
#[test] fn separator_custom_bullet_marker() {
    let c = Config { bullet_marker: "* ".into(), ..Config::default() };
    assert_eq!(utterance_separator("a", "* b", &c), "\n");
    assert_eq!(utterance_separator("a", "- b", &c), " ");
}
#[test] fn separator_no_double_space() {
    assert_eq!(sep("Hello. ", "World."), "");
    assert_eq!(sep("Hello.", " World."), "");
}
#[test] fn separator_nothing_for_empty_next() { assert_eq!(sep("Hello.", ""), ""); }
