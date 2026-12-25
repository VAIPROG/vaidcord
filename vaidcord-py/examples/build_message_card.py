# Compare stdout with tools/message-card.txt before changing shared formatting.
"""Print Discord markup without sending a message."""

from vaidcord import Formatter as fmt


def main() -> None:
    mid = 175928847299117063
    print(fmt.underline("Sound check"), fmt.spoiler("Track 02"))
    print(fmt.quote("Joined\nPlaying"))
    print(
        fmt.strikethrough("Queued"),
        fmt.relative_time(fmt.snowflake_time_ms(mid) // 1000),
    )
    print(fmt.message_link(10, 20, mid))


if __name__ == "__main__":
    main()
