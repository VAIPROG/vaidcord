from vaidcord.formatting import Formatter


def test_message_blocks() -> None:
    assert Formatter.heading("A") == "# A"
    assert Formatter.subheading("A") == "## A"
    assert Formatter.subtext("A") == "-# A"
    assert Formatter.bullets("A", "B") == "- A\n- B"
    assert Formatter.numbered("A", "B") == "1. A\n2. B"
    assert Formatter.numbered() == ""
