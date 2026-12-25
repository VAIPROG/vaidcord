![The VaidCord heroine and robot trace three API routes](../docs/assets/routegen.webp)

[VaidCord](../README.md) · [Local setup](../docs/local.md) · [Reactions](../docs/reactions.md)

# REST response models

Generated from [models.json](models.json) and [routes.txt](routes.txt). Each example shows one item. List endpoints return an array of these items. A question mark means the field can be absent or null. Discord sends snowflakes as strings. Python converts them to integers. TypeScript returns JSON and has no typed model adapter yet.

## Emoji

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/guilds/{guild_id}/emojis` | `typed.list_guild_emojis` | `ListGuildEmojisTyped` | `list_guild_emojis_typed` | `rest.listGuildEmojis` |
| `/guilds/{guild_id}/emojis/{emoji_id}` | `typed.get_guild_emoji` | `GetGuildEmojiTyped` | `get_guild_emoji_typed` | `rest.getGuildEmoji` |
| `/applications/{application_id}/emojis/{emoji_id}` | `typed.get_application_emoji` | `GetApplicationEmojiTyped` | `get_application_emoji_typed` | `rest.getApplicationEmoji` |

`animated: bool?`, `available: bool?`, `id: id?`, `managed: bool?`, `name: str?`, `require_colons: bool?`, `roles: ids?`

```json
{
  "animated": false,
  "available": true,
  "id": "123456789012345682",
  "name": "wave",
  "roles": []
}
```

## Entitlement

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/applications/{application_id}/entitlements/{entitlement_id}` | `typed.get_entitlement` | `GetEntitlementTyped` | `get_entitlement_typed` | `rest.getEntitlement` |
| `/applications/{application_id}/entitlements` | `typed.list_entitlements` | `ListEntitlementsTyped` | `list_entitlements_typed` | `rest.listEntitlements` |

`application_id: id`, `consumed: bool?`, `deleted: bool`, `ends_at: str?`, `guild_id: id?`, `id: id`, `sku_id: id`, `starts_at: str?`, `type: uint`, `user_id: id?`

```json
{
  "application_id": "555",
  "deleted": false,
  "ends_at": null,
  "id": "123456789012345684",
  "sku_id": "123456789012345681",
  "starts_at": null,
  "type": 8,
  "user_id": "77"
}
```

## GuildScheduledEvent

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/guilds/{guild_id}/scheduled-events` | `typed.list_scheduled_events` | `ListScheduledEventsTyped` | `list_scheduled_events_typed` | `rest.listScheduledEvents` |
| `/guilds/{guild_id}/scheduled-events/{event_id}` | `typed.fetch_scheduled_event` | `FetchScheduledEventTyped` | `fetch_scheduled_event_typed` | `rest.fetchScheduledEvent` |

`channel_id: id?`, `creator_id: id?`, `description: str?`, `entity_id: id?`, `entity_type: uint`, `guild_id: id`, `id: id`, `image: str?`, `name: str`, `privacy_level: uint`, `scheduled_end_time: str?`, `scheduled_start_time: str`, `status: uint`, `user_count: uint?`

```json
{
  "channel_id": "42",
  "entity_type": 2,
  "guild_id": "999",
  "id": "123456789012345683",
  "name": "Listening party",
  "privacy_level": 2,
  "scheduled_start_time": "2030-01-01T18:00:00Z",
  "status": 1,
  "user_count": 0
}
```

## SKU

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/applications/{application_id}/skus` | `typed.list_skus` | `ListSkusTyped` | `list_skus_typed` | `rest.listSkus` |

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

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/soundboard-default-sounds` | `typed.list_default_soundboard_sounds` | `ListDefaultSoundboardSoundsTyped` | `list_default_soundboard_sounds_typed` | `rest.listDefaultSoundboardSounds` |
| `/guilds/{guild_id}/soundboard-sounds/{sound_id}` | `typed.get_guild_soundboard_sound` | `GetGuildSoundboardSoundTyped` | `get_guild_soundboard_sound_typed` | `rest.getGuildSoundboardSound` |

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

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/stage-instances/{channel_id}` | `typed.get_stage_instance` | `GetStageInstanceTyped` | `get_stage_instance_typed` | `rest.getStageInstance` |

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

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/guilds/{guild_id}/stickers` | `typed.list_guild_stickers` | `ListGuildStickersTyped` | `list_guild_stickers_typed` | `rest.listGuildStickers` |
| `/stickers/{sticker_id}` | `typed.get_sticker` | `GetStickerTyped` | `get_sticker_typed` | `rest.getSticker` |
| `/guilds/{guild_id}/stickers/{sticker_id}` | `typed.get_guild_sticker` | `GetGuildStickerTyped` | `get_guild_sticker_typed` | `rest.getGuildSticker` |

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

## Subscription

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/skus/{sku_id}/subscriptions/{subscription_id}` | `typed.get_sku_subscription` | `GetSKUSubscriptionTyped` | `get_sku_subscription_typed` | `rest.getSkuSubscription` |
| `/skus/{sku_id}/subscriptions` | `typed.list_sku_subscriptions` | `ListSKUSubscriptionsTyped` | `list_sku_subscriptions_typed` | `rest.listSkuSubscriptions` |

`canceled_at: str?`, `country: str?`, `current_period_end: str`, `current_period_start: str`, `entitlement_ids: ids`, `id: id`, `renewal_sku_ids: ids?`, `sku_ids: ids`, `status: uint`, `user_id: id`

```json
{
  "canceled_at": null,
  "current_period_end": "2030-02-01T00:00:00Z",
  "current_period_start": "2030-01-01T00:00:00Z",
  "entitlement_ids": [
    "123456789012345684"
  ],
  "id": "123456789012345685",
  "renewal_sku_ids": null,
  "sku_ids": [
    "123456789012345681"
  ],
  "status": 0,
  "user_id": "77"
}
```

## VoiceRegion

| GET | Python | Go | Rust | TypeScript (JSON) |
| --- | --- | --- | --- | --- |
| `/guilds/{guild_id}/regions` | `typed.list_guild_voice_regions` | `ListGuildVoiceRegionsTyped` | `list_guild_voice_regions_typed` | `rest.listGuildVoiceRegions` |
| `/voice/regions` | `typed.list_voice_regions` | `ListVoiceRegionsTyped` | `list_voice_regions_typed` | `rest.listVoiceRegions` |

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
