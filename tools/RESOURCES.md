# Typed REST responses

Generated from [models.json](models.json) and [routes.txt](routes.txt). Each example shows one item. List endpoints return an array of these items. A question mark means the field can be absent or null. Discord sends snowflakes as strings. Python converts them to integers.

## SKU

| GET | Python | Go | Rust |
| --- | --- | --- | --- |
| `/applications/{application_id}/skus` | `typed.list_skus` | `ListSkusTyped` | `list_skus_typed` |

`application_id: id`, `flags: uint`, `id: id`, `name: str`, `slug: str`, `type: uint`

```json
{
  "application_id": "555",
  "flags": 4,
  "id": "123456789012345681",
  "name": "Studio",
  "slug": "studio",
  "type": 5
}
```

## SoundboardSound

| GET | Python | Go | Rust |
| --- | --- | --- | --- |
| `/soundboard-default-sounds` | `typed.list_default_soundboard_sounds` | `ListDefaultSoundboardSoundsTyped` | `list_default_soundboard_sounds_typed` |
| `/guilds/{guild_id}/soundboard-sounds/{sound_id}` | `typed.get_guild_soundboard_sound` | `GetGuildSoundboardSoundTyped` | `get_guild_soundboard_sound_typed` |

`available: bool`, `emoji_id: id?`, `emoji_name: str?`, `guild_id: id?`, `name: str`, `sound_id: id`, `volume: float`

```json
{
  "available": true,
  "emoji_id": null,
  "emoji_name": "🔔",
  "name": "Bell",
  "sound_id": "123456789012345679",
  "volume": 0.75
}
```

## StageInstance

| GET | Python | Go | Rust |
| --- | --- | --- | --- |
| `/stage-instances/{channel_id}` | `typed.get_stage_instance` | `GetStageInstanceTyped` | `get_stage_instance_typed` |

`channel_id: id`, `discoverable_disabled: bool?`, `guild_id: id`, `guild_scheduled_event_id: id?`, `id: id`, `privacy_level: uint`, `topic: str`

```json
{
  "channel_id": "123",
  "discoverable_disabled": false,
  "guild_id": "999",
  "guild_scheduled_event_id": null,
  "id": "123456789012345678",
  "privacy_level": 2,
  "topic": "Sound check"
}
```

## Sticker

| GET | Python | Go | Rust |
| --- | --- | --- | --- |
| `/guilds/{guild_id}/stickers` | `typed.list_guild_stickers` | `ListGuildStickersTyped` | `list_guild_stickers_typed` |
| `/stickers/{sticker_id}` | `typed.get_sticker` | `GetStickerTyped` | `get_sticker_typed` |
| `/guilds/{guild_id}/stickers/{sticker_id}` | `typed.get_guild_sticker` | `GetGuildStickerTyped` | `get_guild_sticker_typed` |

`available: bool?`, `description: str?`, `format_type: uint`, `guild_id: id?`, `id: id`, `name: str`, `pack_id: id?`, `sort_value: uint?`, `tags: str`, `type: uint`

```json
{
  "available": true,
  "description": null,
  "format_type": 1,
  "guild_id": "999",
  "id": "123456789012345680",
  "name": "Wave",
  "tags": "👋",
  "type": 2
}
```

## VoiceRegion

| GET | Python | Go | Rust |
| --- | --- | --- | --- |
| `/guilds/{guild_id}/regions` | `typed.list_guild_voice_regions` | `ListGuildVoiceRegionsTyped` | `list_guild_voice_regions_typed` |
| `/voice/regions` | `typed.list_voice_regions` | `ListVoiceRegionsTyped` | `list_voice_regions_typed` |

`custom: bool`, `deprecated: bool`, `id: str`, `name: str`, `optimal: bool`

```json
{
  "custom": false,
  "deprecated": false,
  "id": "us-west",
  "name": "US West",
  "optimal": true
}
```
