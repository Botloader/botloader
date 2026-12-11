use std::str::FromStr;

use crate::{discord::channel::ChannelType, util::NotBigU64};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use twilight_model::id::Id;

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/MessageActivity.ts")]
pub struct MessageActivity {
    pub kind: MessageActivityType,
    pub party_id: Option<String>,
}

impl From<twilight_model::channel::message::MessageActivity> for MessageActivity {
    fn from(v: twilight_model::channel::message::MessageActivity) -> Self {
        Self {
            kind: v.kind.into(),
            party_id: v.party_id,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize, TS)]
#[ts(export)]
#[ts(export_to = "bindings/discord/MessageActivityType.ts")]
pub enum MessageActivityType {
    Join,
    Spectate,
    Listen,
    JoinRequest,
}

impl From<twilight_model::channel::message::MessageActivityType> for MessageActivityType {
    fn from(v: twilight_model::channel::message::MessageActivityType) -> Self {
        match v {
            twilight_model::channel::message::MessageActivityType::Join => Self::Join,
            twilight_model::channel::message::MessageActivityType::Spectate => Self::Spectate,
            twilight_model::channel::message::MessageActivityType::Listen => Self::Listen,
            twilight_model::channel::message::MessageActivityType::JoinRequest => Self::JoinRequest,
            _ => todo!(),
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/MessageApplication.ts")]
pub struct MessageApplication {
    pub cover_image: Option<String>,
    pub description: String,
    pub icon: Option<String>,
    pub id: String,
    pub name: String,
}

impl From<twilight_model::channel::message::MessageApplication> for MessageApplication {
    fn from(v: twilight_model::channel::message::MessageApplication) -> Self {
        Self {
            cover_image: v.cover_image.as_ref().map(ToString::to_string),
            description: v.description,
            icon: v.icon.as_ref().map(ToString::to_string),
            id: v.id.to_string(),
            name: v.name,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/AttachmentFlags.ts")]
pub struct AttachmentFlags {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_clip: Option<bool>, //  1 << 0	this attachment is a Clip from a stream
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_thumbnail: Option<bool>, //  1 << 1	this attachment is the thumbnail of a thread in a media channel, displayed in the grid but not on the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_spoiler: Option<bool>, //  1 << 3	this attachment was marked as a spoiler and is blurred until clicked
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub contains_explicit_content: Option<bool>, //  1 << 4	this attachment was flagged as explicit by Discord's content scanning
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_animated: Option<bool>, //  1 << 5	this attachment is an animated image
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub contains_gore_content: Option<bool>, //  1 << 6	this attachment was flagged as gore by Discord's content scanning
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub contains_self_harm_content: Option<bool>, //  1 << 7	this attachment was flagged as self-harm by Discord's content scanning
}


impl From<twilight_model::channel::AttachmentFlags> for AttachmentFlags {
    fn from(v: twilight_model::channel::AttachmentFlags) -> Self {
        use twilight_model::channel::AttachmentFlags as TwilightAttachmentFlags;

        Self {
            is_clip: Some(v.contains(TwilightAttachmentFlags::IS_CLIP)),
            is_thumbnail: Some(v.contains(TwilightAttachmentFlags::IS_THUMBNAIL)),
            is_spoiler: Some(v.contains(TwilightAttachmentFlags::IS_SPOILER)),
            is_animated: Some(v.contains(TwilightAttachmentFlags::IS_ANIMATED)),
            contains_explicit_content: Some(v.contains(TwilightAttachmentFlags::CONTAINS_EXPLICIT_CONTENT)),
            contains_gore_content: Some(v.contains(TwilightAttachmentFlags::CONTAINS_GORE_CONTENT)),
            contains_self_harm_content: Some(v.contains(TwilightAttachmentFlags::CONTAINS_SELF_HARM_CONTENT)),
        }
    }
}

impl From<AttachmentFlags> for twilight_model::channel::AttachmentFlags {
    fn from(v: AttachmentFlags) -> Self {
        let mut out = Self::empty();
        if matches!(v.is_clip, Some(true)) {
            out |= Self::IS_CLIP;
        }
        if matches!(v.is_thumbnail, Some(true)) {
            out |= Self::IS_THUMBNAIL;
        }
        if matches!(v.is_spoiler, Some(true)) {
            out |= Self::IS_SPOILER;
        }
        if matches!(v.is_animated, Some(true)) {
            out |= Self::IS_ANIMATED;
        }

        out
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[ts(export)]
#[ts(export_to = "bindings/discord/MessageType.ts")]
pub enum MessageType {
    Regular,
    RecipientAdd,
    RecipientRemove,
    Call,
    ChannelNameChange,
    ChannelIconChange,
    ChannelMessagePinned,
    GuildMemberJoin,
    UserPremiumSub,
    UserPremiumSubTier1,
    UserPremiumSubTier2,
    UserPremiumSubTier3,
    ChannelFollowAdd,
    GuildDiscoveryDisqualified,
    GuildDiscoveryRequalified,
    GuildDiscoveryGracePeriodInitialWarning,
    GuildDiscoveryGracePeriodFinalWarning,
    Reply,
    GuildInviteReminder,
    ChatInputCommand,
    ThreadCreated,
    ThreadStarterMessage,
    ContextMenuCommand,
    AutoModerationAction,
    RoleSubscriptionPurchase,
    InteractionPremiumUpsell,
    GuildApplicationPremiumSubscription,
    StageEnd,
    StageSpeaker,
    StageStart,
    StageTopic,
    GuildIncidentAlertModeEnabled,
    GuildIncidentAlertModeDisabled,
    GuildIncidentReportRaid,
    GuildIncidentReportRaidFalseAlarm,
    PurchaseNotification,
    PollResult,
    /// A message type botloader doesn't know about yet, see the `kindId` field for the raw
    /// discord message type id.
    Unknown,
}

impl From<twilight_model::channel::message::MessageType> for MessageType {
    fn from(v: twilight_model::channel::message::MessageType) -> Self {
        use twilight_model::channel::message::MessageType as TwilightMessageType;

        match v {
            TwilightMessageType::Regular => Self::Regular,
            TwilightMessageType::RecipientAdd => Self::RecipientAdd,
            TwilightMessageType::RecipientRemove => Self::RecipientRemove,
            TwilightMessageType::Call => Self::Call,
            TwilightMessageType::ChannelNameChange => Self::ChannelNameChange,
            TwilightMessageType::ChannelIconChange => Self::ChannelIconChange,
            TwilightMessageType::ChannelMessagePinned => Self::ChannelMessagePinned,
            TwilightMessageType::UserJoin => Self::GuildMemberJoin,
            TwilightMessageType::GuildBoost => Self::UserPremiumSub,
            TwilightMessageType::GuildBoostTier1 => Self::UserPremiumSubTier1,
            TwilightMessageType::GuildBoostTier2 => Self::UserPremiumSubTier2,
            TwilightMessageType::GuildBoostTier3 => Self::UserPremiumSubTier3,
            TwilightMessageType::ChannelFollowAdd => Self::ChannelFollowAdd,
            TwilightMessageType::GuildDiscoveryDisqualified => Self::GuildDiscoveryDisqualified,
            TwilightMessageType::GuildDiscoveryRequalified => Self::GuildDiscoveryRequalified,
            TwilightMessageType::GuildDiscoveryGracePeriodInitialWarning => {
                Self::GuildDiscoveryGracePeriodInitialWarning
            }
            TwilightMessageType::GuildDiscoveryGracePeriodFinalWarning => {
                Self::GuildDiscoveryGracePeriodFinalWarning
            }
            TwilightMessageType::Reply => Self::Reply,
            TwilightMessageType::GuildInviteReminder => Self::GuildInviteReminder,
            TwilightMessageType::ThreadCreated => Self::ThreadCreated,
            TwilightMessageType::ThreadStarterMessage => Self::ThreadStarterMessage,
            TwilightMessageType::ContextMenuCommand => Self::ContextMenuCommand,
            TwilightMessageType::ChatInputCommand => Self::ChatInputCommand,
            TwilightMessageType::AutoModerationAction => Self::AutoModerationAction,
            TwilightMessageType::RoleSubscriptionPurchase => Self::RoleSubscriptionPurchase,
            TwilightMessageType::InteractionPremiumUpsell => Self::InteractionPremiumUpsell,
            TwilightMessageType::GuildApplicationPremiumSubscription => {
                Self::GuildApplicationPremiumSubscription
            }
            TwilightMessageType::StageEnd => Self::StageEnd,
            TwilightMessageType::StageSpeaker => Self::StageSpeaker,
            TwilightMessageType::StageStart => Self::StageStart,
            TwilightMessageType::StageTopic => Self::StageTopic,
            TwilightMessageType::GuildIncidentAlertModeEnabled => {
                Self::GuildIncidentAlertModeEnabled
            }
            TwilightMessageType::GuildIncidentAlertModeDisabled => {
                Self::GuildIncidentAlertModeDisabled
            }
            TwilightMessageType::GuildIncidentReportRaid => Self::GuildIncidentReportRaid,
            TwilightMessageType::GuildIncidentReportRaidFalseAlarm => {
                Self::GuildIncidentReportRaidFalseAlarm
            }
            TwilightMessageType::PurchaseNotification => Self::PurchaseNotification,
            TwilightMessageType::PollResult => Self::PollResult,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/ChannelMention.ts")]
pub struct ChannelMention {
    pub guild_id: String,
    pub id: String,
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub name: String,
}

impl TryFrom<twilight_model::channel::ChannelMention> for ChannelMention {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::ChannelMention) -> Result<Self, Self::Error> {
        Ok(Self {
            guild_id: v.guild_id.to_string(),
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            name: v.name,
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/MessageReaction.ts")]
pub struct MessageReaction {
    pub count: NotBigU64,
    pub emoji: ReactionType,
    pub me: bool,
}

impl From<twilight_model::channel::message::Reaction> for MessageReaction {
    fn from(v: twilight_model::channel::message::Reaction) -> Self {
        Self {
            count: NotBigU64(v.count),
            emoji: v.emoji.into(),
            me: v.me,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
#[ts(export_to = "bindings/discord/ReactionType.ts")]
pub enum ReactionType {
    Custom {
        #[serde(default)]
        animated: bool,
        // Even though it says that the id can be nil in the docs,
        // it is a bit misleading as that should only happen when
        // the reaction is a unicode emoji and then it is caught by
        // the other variant.
        id: String,
        // Name is nil if the emoji data is no longer avaiable, for
        // example if the emoji have been deleted off the guild.
        name: Option<String>,
    },
    Unicode {
        unicode: String,
    },
}

impl From<twilight_model::channel::message::EmojiReactionType> for ReactionType {
    fn from(v: twilight_model::channel::message::EmojiReactionType) -> Self {
        match v {
            twilight_model::channel::message::EmojiReactionType::Custom { animated, name, id } => {
                Self::Custom {
                    animated,
                    name,
                    id: id.to_string(),
                }
            }
            twilight_model::channel::message::EmojiReactionType::Unicode { name } => {
                Self::Unicode { unicode: name }
            }
        }
    }
}

impl From<ReactionType> for twilight_model::channel::message::EmojiReactionType {
    fn from(v: ReactionType) -> Self {
        match v {
            ReactionType::Custom { animated, name, id } => Self::Custom {
                animated,
                name,
                // TODO: maybe we change to TryFrom instead?
                // or just keep it like this and silently fail i guess?
                //
                // Realistically this won't really change the behaviour if the user passes in
                // a invalid custom emoji id
                id: Id::from_str(&id).unwrap_or_else(|_| Id::new(1)),
            },
            ReactionType::Unicode { unicode } => Self::Unicode { name: unicode },
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[ts(export)]
#[ts(export_to = "bindings/discord/SendEmoji.ts")]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
pub enum SendEmoji {
    Custom {
        // Even though it says that the id can be nil in the docs,
        // it is a bit misleading as that should only happen when
        // the reaction is a unicode emoji and then it is caught by
        // the other variant.
        id: String,
        // Name is nil if the emoji data is no longer avaiable, for
        // example if the emoji have been deleted off the guild.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        name: Option<String>,
    },
    Unicode {
        unicode: String,
    },
}

impl<'a> From<&'a SendEmoji>
    for twilight_http::request::channel::reaction::RequestReactionType<'a>
{
    fn from(v: &'a SendEmoji) -> Self {
        match v {
            SendEmoji::Custom { name, id } => Self::Custom {
                name: name.as_deref(),
                // TODO: maybe we change to TryFrom instead?
                // or just keep it like this and silently fail i guess?
                //
                // Realistically this won't really change the behaviour if the user passes in
                // a invalid custom emoji id it will be handled on discord's end and an
                // error will be thrown there, were just changing where were catching the error is all
                id: Id::from_str(id).unwrap_or_else(|_| Id::new(1)),
            },
            SendEmoji::Unicode { unicode } => Self::Unicode { name: unicode },
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/MessageReference.ts")]
pub struct MessageReference {
    pub channel_id: Option<String>,
    pub guild_id: Option<String>,
    pub message_id: Option<String>,
    pub fail_if_not_exists: Option<bool>,
}

impl From<twilight_model::channel::message::MessageReference> for MessageReference {
    fn from(v: twilight_model::channel::message::MessageReference) -> Self {
        Self {
            channel_id: v.channel_id.as_ref().map(ToString::to_string),
            guild_id: v.guild_id.as_ref().map(ToString::to_string),
            message_id: v.message_id.as_ref().map(ToString::to_string),
            fail_if_not_exists: v.fail_if_not_exists,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings/discord/MessageFlags.ts")]
pub struct MessageFlags {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub crossposted: Option<bool>, //  1 << 0	this message has been published to subscribed channels (via Channel Following)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_crosspost: Option<bool>, //  1 << 1	this message originated from a message in another channel (via Channel Following)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suppress_embeds: Option<bool>, //  1 << 2	do not include any embeds when serializing this message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source_message_deleted: Option<bool>, //  1 << 3	the source message for this crosspost has been deleted (via Channel Following)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub urgent: Option<bool>, //  1 << 4	this message came from the urgent message system
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub has_thread: Option<bool>, //  1 << 5	this message has an associated thread, with the same id as the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ephemeral: Option<bool>, //  1 << 6	this message is only visible to the user who invoked the Interaction
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub loading: Option<bool>, //  1 << 7	this message is an Interaction Response and the bot is "thinking"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failed_to_mention_some_roles_in_thread: Option<bool>, //  1 << 8	this message failed to mention some roles and add their members to the thread
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suppress_notifications: Option<bool>, // 1 << 12	this message will not trigger push and desktop notifications
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_voice_message: Option<bool>, // 1 << 13	this message is a voice message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub has_snapshot: Option<bool>, // 1 << 14	this message has a snapshot (via Message Forwarding)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_components_v2: Option<bool>, // 1 << 15	allows you to create fully component-driven messages
}

impl From<twilight_model::channel::message::MessageFlags> for MessageFlags {
    fn from(v: twilight_model::channel::message::MessageFlags) -> Self {
        use twilight_model::channel::message::MessageFlags as TwilightMessageFlags;

        Self {
            crossposted: Some(v.contains(TwilightMessageFlags::CROSSPOSTED)),
            is_crosspost: Some(v.contains(TwilightMessageFlags::IS_CROSSPOST)),
            suppress_embeds: Some(v.contains(TwilightMessageFlags::SUPPRESS_EMBEDS)),
            source_message_deleted: Some(v.contains(TwilightMessageFlags::SOURCE_MESSAGE_DELETED)),
            urgent: Some(v.contains(TwilightMessageFlags::URGENT)),
            has_thread: Some(v.contains(TwilightMessageFlags::HAS_THREAD)),
            ephemeral: Some(v.contains(TwilightMessageFlags::EPHEMERAL)),
            loading: Some(v.contains(TwilightMessageFlags::LOADING)),
            failed_to_mention_some_roles_in_thread: Some(
                v.contains(TwilightMessageFlags::FAILED_TO_MENTION_SOME_ROLES_IN_THREAD),
            ),
            suppress_notifications: Some(v.contains(TwilightMessageFlags::SUPPRESS_NOTIFICATIONS)),
            is_voice_message: Some(v.contains(TwilightMessageFlags::IS_VOICE_MESSAGE)),
            has_snapshot: Some(v.contains(TwilightMessageFlags::HAS_SNAPSHOT)),
            is_components_v2: Some(v.contains(TwilightMessageFlags::IS_COMPONENTS_V2)),
        }
    }
}

impl From<MessageFlags> for twilight_model::channel::message::MessageFlags {
    fn from(v: MessageFlags) -> Self {
        let mut out = Self::empty();
        if matches!(v.crossposted, Some(true)) {
            out |= Self::CROSSPOSTED;
        }
        if matches!(v.is_crosspost, Some(true)) {
            out |= Self::IS_CROSSPOST;
        }
        if matches!(v.suppress_embeds, Some(true)) {
            out |= Self::SUPPRESS_EMBEDS;
        }
        if matches!(v.source_message_deleted, Some(true)) {
            out |= Self::SOURCE_MESSAGE_DELETED;
        }
        if matches!(v.urgent, Some(true)) {
            out |= Self::URGENT;
        }
        if matches!(v.has_thread, Some(true)) {
            out |= Self::HAS_THREAD;
        }
        if matches!(v.ephemeral, Some(true)) {
            out |= Self::EPHEMERAL;
        }
        if matches!(v.loading, Some(true)) {
            out |= Self::LOADING;
        }
        if matches!(v.failed_to_mention_some_roles_in_thread, Some(true)) {
            out |= Self::FAILED_TO_MENTION_SOME_ROLES_IN_THREAD;
        }
        if matches!(v.suppress_notifications, Some(true)) {
            out |= Self::SUPPRESS_NOTIFICATIONS
        }
        if matches!(v.is_voice_message, Some(true)) {
            out |= Self::IS_VOICE_MESSAGE
        }
        if matches!(v.has_snapshot, Some(true)) {
            out |= Self::HAS_SNAPSHOT;
        }
        if matches!(v.is_components_v2, Some(true)) {
            out |= Self::IS_COMPONENTS_V2;
        }

        out
    }
}
