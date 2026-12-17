use voice_rules::{process, Config};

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
