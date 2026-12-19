# Python bot recipes

[Install MockCord and try Echo](../../docs/examples.md) · [Python migration](../docs/MOCK.md)

Run from vaidcord-py. Use `uv run --locked python examples/Your_First_ECHO_bot.py`
for one file or `uv run --locked python -m examples.meetup` for a package.

| Goal | Files | Setup |
|---|---|---|
| Route commands | Your_First_ECHO_bot.py, meetup | Managed MockCord, optional --live |
| Share a room | Two_Bots_One_Room.py, moon_base | Managed MockCord |
| Organize features | pocket_arcade, pizza_party, quiet_library, tiny_todos | Managed MockCord |
| Add dependencies | Byte_Bistro.py, Emoji_Translator.py, Slug_Shop.py, typo_detective | Managed MockCord with `--extra examples` |
| Test a signup or reactions | mockcord_signup.py, local_reactions.py | Managed MockCord |
| Confirm a button or read stage 42 | confirm_local.py, local_stage.py | Shared MockCord |
| Build payloads and links | message_card.py, oauth2_examples.py, oauth2_workflow.py | Inspect output locally |
| Study event handling | advanced_router_di.py, filters_showcase.py, fsm_conversation.py, intents_permissions_bot.py | Live Discord, requires DISCORD_BOT_TOKEN |
| Try Discord actions | polls_bot.py, send_dm_to_user.py, slash_commands.py | Use a test guild and consenting recipient |
| Check audio | voice_check.py, voice_dave_reference.py, voice_play_and_record.py, voice_showcase.py | [Voice guide](../../docs/voice.md), ask before recording |
| Test webhook requests | webhooks.py | [Local recorder](../../docs/webhooks.md) |

Stop a shared server before running managed examples. See the [command and dependency table](../../docs/examples.md) for test inputs.
