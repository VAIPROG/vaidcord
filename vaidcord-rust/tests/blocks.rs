#[test]
fn message_blocks() {
    assert_eq!(vaidcord::heading("A"), "# A");
    assert_eq!(vaidcord::subheading("A"), "## A");
    assert_eq!(vaidcord::subtext("A"), "-# A");
    assert_eq!(vaidcord::bullets(&["A", "B"]), "- A\n- B");
    assert_eq!(vaidcord::numbered(&["A", "B"]), "1. A\n2. B");
}
