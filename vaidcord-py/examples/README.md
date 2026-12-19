# Python bot recipes

[Install MockCord and try Echo](../../docs/examples.md) · [Python migration](../docs/MOCK.md)

Run from vaidcord-py. Use `uv run --locked python examples/Your_First_ECHO_bot.py`
for one file or `uv run --locked python -m examples.meetup_rsvp` for a package.

| Goal | Files | Setup |
|---|---|---|
| Handle reports | [mod_desk](mod_desk/) | Shared MockCord, `uv run --locked python -m examples.mod_desk` |
| Route commands | [Your_First_ECHO_bot.py](Your_First_ECHO_bot.py), [meetup_rsvp](meetup_rsvp) | Managed MockCord, optional --live |
| Share a room | [Two_Bots_One_Room.py](Two_Bots_One_Room.py), [moon_base](moon_base) | Managed MockCord |
| Organize features | [pocket_arcade](pocket_arcade), [pizza_party](pizza_party), [quiet_library](quiet_library), [tiny_todos](tiny_todos) | Managed MockCord |
| Add dependencies | [Byte_Bistro.py](Byte_Bistro.py), [Emoji_Translator.py](Emoji_Translator.py), [Slug_Shop.py](Slug_Shop.py), [typo_detective](typo_detective) | Managed MockCord with `--extra examples` |
| Test a signup or reactions | [signup_in_mockcord.py](signup_in_mockcord.py), [two_bot_vote.py](two_bot_vote.py) | Managed MockCord |
| Confirm a button or read stage 42 | [confirm_a_seat.py](confirm_a_seat.py), [inspect_stage.py](inspect_stage.py) | Shared MockCord |
| Build payloads and links | [build_message_card.py](build_message_card.py), [build_install_links.py](build_install_links.py), [oauth_token_walkthrough.py](oauth_token_walkthrough.py) | Inspect output locally |
| Study event handling | [inject_command_services.py](inject_command_services.py), [filter_chat_events.py](filter_chat_events.py), [signup_conversation.py](signup_conversation.py), [check_bot_permissions.py](check_bot_permissions.py) | Live Discord, requires DISCORD_BOT_TOKEN |
| Try Discord actions | [launch_a_poll.py](launch_a_poll.py), [send_a_dm.py](send_a_dm.py), [register_guild_commands.py](register_guild_commands.py) | Use a test guild and consenting recipient |
| Check audio | [check_voice_roundtrip.py](check_voice_roundtrip.py), [simulate_dave_session.py](simulate_dave_session.py), [play_and_record_audio.py](play_and_record_audio.py), [stream_voice_audio.py](stream_voice_audio.py) | [Voice guide](../../docs/voice.md), ask before recording |
| Test webhook requests | [verify_webhooks.py](verify_webhooks.py) | [Local recorder](../../docs/webhooks.md) |

Stop a shared server before running managed examples. See the [command and dependency table](../../docs/examples.md) for test inputs.
