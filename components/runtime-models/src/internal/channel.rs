use serde::{Deserialize, Serialize};
use ts_rs::TS;
use twilight_model::channel::ChannelType as TwilightChannelType;
use twilight_model::http::channel_position::Position;
use twilight_model::id::{marker::ChannelMarker, Id};
use twilight_validate::channel::ChannelValidationError;

use crate::{
    discord::channel::{AnyChannelType, ChannelFlags, ChannelType, ForumLayout, ForumSortOrder, PermissionOverwrite, ThreadMetadata, VideoQualityMode},
    internal::member::Member,
    util::NotBigU64,
};

use super::messages::{Message, OpCreateMessageFields};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "IDefaultReaction")]
#[ts(export_to = "bindings/internal/IDefaultReaction.ts")]
#[serde(rename_all = "camelCase")]
pub struct DefaultReaction {
    pub emoji_id: Option<String>,
    pub emoji_name: Option<String>,
}

impl From<twilight_model::channel::forum::DefaultReaction> for DefaultReaction {
    fn from(v: twilight_model::channel::forum::DefaultReaction) -> Self {
        Self {
            emoji_id: v.emoji_id.as_ref().map(ToString::to_string),
            emoji_name: v.emoji_name
        }
    }
}

impl TryFrom<DefaultReaction> for twilight_model::channel::forum::DefaultReaction {
    type Error = ();

    fn try_from(v: DefaultReaction) -> Result<Self, Self::Error> {
        Ok(Self {
            emoji_id: if let Some(e) = &v.emoji_id {
                Some(Id::new_checked(e.parse().map_err(|_| ())?).ok_or(())?)
            } else {
                None
            },
            emoji_name: v.emoji_name
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "IForumTag")]
#[ts(export_to = "bindings/internal/IForumTag.ts")]
#[serde(rename_all = "camelCase")]
pub struct ForumTag {
    pub id: String,
    pub name: String,
    pub moderated: bool,
    pub emoji_id: Option<String>,
    pub emoji_name: Option<String>,
}

impl From<twilight_model::channel::forum::ForumTag> for ForumTag {
    fn from(v: twilight_model::channel::forum::ForumTag) -> Self {
        Self {
            id: v.id.to_string(),
            name: v.name,
            moderated: v.moderated,
            emoji_id: v.emoji_id.as_ref().map(ToString::to_string),
            emoji_name: v.emoji_name
        }
    }
}

impl TryFrom<ForumTag> for twilight_model::channel::forum::ForumTag {
    type Error = ();

    fn try_from(v: ForumTag) -> Result<Self, Self::Error> {
        Ok(Self {
            // Allow zero for the id because Discord will simply create a new tag if the ID doesn't exist
            id: unsafe { Id::new_unchecked(v.id.parse().map_err(|_| ())?) },
            name: v.name,
            moderated: v.moderated,
            emoji_id: if let Some(e) = &v.emoji_id {
                Some(Id::new_checked(e.parse().map_err(|_| ())?).ok_or(())?)
            } else {
                None
            },
            emoji_name: v.emoji_name
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(untagged)]
#[ts(export, rename = "InternalGuildChannel")]
#[ts(export_to = "bindings/internal/GuildChannel.ts")]
pub enum GuildChannel {
    Category(CategoryChannel),
    NewsThread(Box<NewsThread>),
    PrivateThread(Box<PrivateThread>),
    PublicThread(Box<PublicThread>),
    Text(TextChannel),
    Voice(VoiceChannel),
    Stage(VoiceChannel),
    GuildDirectory(TextChannel),
    Forum(TextChannel),
    Unknown(UnknownChannel),
}

impl TryFrom<twilight_model::channel::Channel> for GuildChannel {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, anyhow::Error> {
        match v.kind {
            TwilightChannelType::GuildCategory => Ok(Self::Category(v.try_into()?)),
            TwilightChannelType::AnnouncementThread => {
                Ok(Self::NewsThread(Box::new(v.try_into()?)))
            }
            TwilightChannelType::PrivateThread => Ok(Self::PrivateThread(Box::new(v.try_into()?))),
            TwilightChannelType::PublicThread => Ok(Self::PublicThread(Box::new(v.try_into()?))),

            TwilightChannelType::GuildText | TwilightChannelType::GuildAnnouncement => {
                Ok(Self::Text(v.try_into()?))
            }

            TwilightChannelType::GuildVoice => Ok(Self::Voice(v.try_into()?)),
            TwilightChannelType::GuildStageVoice => Ok(Self::Stage(v.try_into()?)),

            TwilightChannelType::GuildDirectory => Ok(Self::GuildDirectory(v.try_into()?)),
            TwilightChannelType::GuildMedia | TwilightChannelType::GuildForum => {
                Ok(Self::Forum(v.try_into()?))
            }
            _ => Ok(Self::Unknown(v.into())),
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "IUnknownChannel")]
#[ts(export_to = "bindings/internal/UnknownChannel.ts")]
#[serde(rename_all = "camelCase")]
pub struct UnknownChannel {
    pub id: String,
    #[ts(type = "'Unknown'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub name: String,
    pub parent_id: Option<String>,
    pub position: Option<i32>,
    pub permission_overwrites: Vec<PermissionOverwrite>,
}

impl From<twilight_model::channel::Channel> for UnknownChannel {
    fn from(v: twilight_model::channel::Channel) -> Self {
        Self {
            id: v.id.to_string(),
            kind: ChannelType::Unknown,
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            name: v.name.unwrap_or_default(),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            position: v.position,
            permission_overwrites: v
                .permission_overwrites
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "IVoiceChannel")]
#[ts(export_to = "bindings/internal/VoiceChannel.ts")]
#[serde(rename_all = "camelCase")]
pub struct VoiceChannel {
    pub bitrate: u32,
    pub id: String,
    #[ts(type = "'Voice'|'StageVoice'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub name: String,
    pub parent_id: Option<String>,
    pub permission_overwrites: Vec<PermissionOverwrite>,
    pub position: i32,
    pub rtc_region: Option<String>,
    pub user_limit: Option<u32>,
    pub video_quality_mode: Option<VideoQualityMode>,
}

impl TryFrom<twilight_model::channel::Channel> for VoiceChannel {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, Self::Error> {
        Ok(Self {
            bitrate: v.bitrate.unwrap_or_default(),
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            name: v.name.unwrap_or_default(),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            permission_overwrites: v
                .permission_overwrites
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
            position: v.position.unwrap_or_default(),
            rtc_region: v.rtc_region,
            user_limit: v.user_limit,
            video_quality_mode: v.video_quality_mode.map(Into::into),
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "ITextChannel")]
#[ts(export_to = "bindings/internal/TextChannel.ts")]
#[serde(rename_all = "camelCase")]
pub struct TextChannel {
    pub id: String,
    #[ts(type = "'Text'|'News'|'Forum'|'Media'|'GuildDirectory'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub last_pin_timestamp: Option<NotBigU64>,
    pub name: String,
    pub nsfw: bool,
    pub parent_id: Option<String>,
    pub permission_overwrites: Vec<PermissionOverwrite>,
    pub position: i32,
    pub rate_limit_per_user: Option<u16>,
    pub default_thread_rate_limit_per_user: Option<u16>,
    pub topic: Option<String>,
    pub available_tags: Option<Vec<ForumTag>>,
    pub default_forum_layout: Option<ForumLayout>,
    pub default_reaction_emoji: Option<DefaultReaction>,
    pub default_sort_order: Option<ForumSortOrder>,
}

impl TryFrom<twilight_model::channel::Channel> for TextChannel {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, anyhow::Error> {
        Ok(Self {
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            last_pin_timestamp: v
                .last_pin_timestamp
                .map(|e| NotBigU64(e.as_micros() as u64 / 1000)),
            name: v.name.unwrap_or_default(),
            nsfw: v.nsfw.unwrap_or_default(),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            permission_overwrites: v
                .permission_overwrites
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
            position: v.position.unwrap_or_default(),
            rate_limit_per_user: v.rate_limit_per_user,
            topic: v.topic,
            available_tags: v
                .available_tags
                .map(|v| v.into_iter().map(Into::into).collect()),
            default_forum_layout: v.default_forum_layout.map(Into::into),
            default_reaction_emoji: v.default_reaction_emoji.map(Into::into),
            default_sort_order: v.default_sort_order.map(Into::into),
            default_thread_rate_limit_per_user: v.default_thread_rate_limit_per_user.map(Into::into),
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "IPublicThread")]
#[ts(export_to = "bindings/internal/PublicThread.ts")]
#[serde(rename_all = "camelCase")]
pub struct PublicThread {
    pub default_auto_archive_duration_minutes: Option<u32>,
    pub id: String,
    #[ts(type = "'PublicThread'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub member: Option<SelfThreadMember>,
    pub member_count: i8,
    pub message_count: u32,
    pub name: String,
    pub owner_id: Option<String>,
    pub parent_id: Option<String>,
    pub rate_limit_per_user: Option<u16>,
    pub thread_metadata: ThreadMetadata,
    pub applied_tags: Vec<String>,
}

impl TryFrom<twilight_model::channel::Channel> for PublicThread {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, anyhow::Error> {
        Ok(Self {
            default_auto_archive_duration_minutes: v
                .default_auto_archive_duration
                .map(|v| v.number() as u32),
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            member: v.member.map(Into::into),
            member_count: v.member_count.unwrap_or_default(),
            message_count: v.message_count.unwrap_or_default(),
            name: v.name.unwrap_or_default(),
            owner_id: v.owner_id.as_ref().map(ToString::to_string),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            rate_limit_per_user: v.rate_limit_per_user,
            thread_metadata: v.thread_metadata.unwrap_or_else(empty_thread_meta).into(),
            applied_tags: v
                .applied_tags
                .map(|v| v.iter().map(ToString::to_string).collect())
                .unwrap_or_default(),
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "IPrivateThread")]
#[ts(export_to = "bindings/internal/PrivateThread.ts")]
#[serde(rename_all = "camelCase")]
pub struct PrivateThread {
    pub default_auto_archive_duration_minutes: Option<u32>,
    pub id: String,
    pub invitable: Option<bool>,
    #[ts(type = "'PrivateThread'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub member: Option<SelfThreadMember>,
    pub member_count: i8,
    pub message_count: u32,
    pub name: String,
    pub owner_id: Option<String>,
    pub parent_id: Option<String>,
    pub permission_overwrites: Vec<PermissionOverwrite>,
    pub rate_limit_per_user: Option<u16>,
    pub thread_metadata: ThreadMetadata,
}

impl TryFrom<twilight_model::channel::Channel> for PrivateThread {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, anyhow::Error> {
        Ok(Self {
            default_auto_archive_duration_minutes: v
                .default_auto_archive_duration
                .map(|v| v.number() as u32),
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            member: v.member.map(Into::into),
            member_count: v.member_count.unwrap_or_default(),
            message_count: v.message_count.unwrap_or_default(),
            name: v.name.unwrap_or_default(),
            owner_id: v.owner_id.as_ref().map(ToString::to_string),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            rate_limit_per_user: v.rate_limit_per_user,
            thread_metadata: v.thread_metadata.unwrap_or_else(empty_thread_meta).into(),
            permission_overwrites: v
                .permission_overwrites
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
            invitable: v.invitable,
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "INewsThread")]
#[ts(export_to = "bindings/internal/NewsThread.ts")]
#[serde(rename_all = "camelCase")]
pub struct NewsThread {
    pub default_auto_archive_duration_minutes: Option<u32>,
    pub id: String,
    #[ts(type = "'NewsThread'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub member: Option<SelfThreadMember>,
    pub member_count: i8,
    pub message_count: u32,
    pub name: String,
    pub owner_id: Option<String>,
    pub parent_id: Option<String>,
    pub rate_limit_per_user: Option<u16>,
    pub thread_metadata: ThreadMetadata,
}

impl TryFrom<twilight_model::channel::Channel> for NewsThread {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<Self, anyhow::Error> {
        Ok(Self {
            default_auto_archive_duration_minutes: v
                .default_auto_archive_duration
                .map(|v| v.number() as u32),
            id: v.id.to_string(),
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            member: v.member.map(Into::into),
            member_count: v.member_count.unwrap_or_default(),
            message_count: v.message_count.unwrap_or_default(),
            name: v.name.unwrap_or_default(),
            owner_id: v.owner_id.as_ref().map(ToString::to_string),
            parent_id: v.parent_id.as_ref().map(ToString::to_string),
            rate_limit_per_user: v.rate_limit_per_user,
            thread_metadata: v.thread_metadata.unwrap_or_else(empty_thread_meta).into(),
        })
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "IThreadMember")]
#[ts(export_to = "bindings/internal/ThreadMember.ts")]
#[serde(rename_all = "camelCase")]
pub struct ThreadMember {
    // Removed as the values aren't documented anywhere and i want to make a proper
    // abstraction for this similar to UserFlags and the like.
    // pub flags: NotBigU64,
    pub id: Option<String>,
    pub join_timestamp: NotBigU64,
    pub member: Option<Member>,

    // Unsure if presence is provided without presence intent
    // pub presence: Option<Presence>,
    pub user_id: Option<String>,
}

impl From<twilight_model::channel::thread::ThreadMember> for ThreadMember {
    fn from(v: twilight_model::channel::thread::ThreadMember) -> Self {
        Self {
            // flags: NotBigU64(v.flags),
            id: v.id.as_ref().map(ToString::to_string),
            join_timestamp: NotBigU64(v.join_timestamp.as_micros() as u64 / 1000),
            member: v.member.map(Into::into),
            user_id: v.user_id.as_ref().map(ToString::to_string),
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "ISelfThreadMember")]
#[ts(export_to = "bindings/internal/ISelfThreadMember.ts")]
#[serde(rename_all = "camelCase")]
pub struct SelfThreadMember {
    // Removed as the values aren't documented anywhere and i want to make a proper
    // abstraction for this similar to UserFlags and the like.
    // pub flags: NotBigU64,
    pub join_timestamp: NotBigU64,
}

impl From<twilight_model::channel::thread::ThreadMember> for SelfThreadMember {
    fn from(v: twilight_model::channel::thread::ThreadMember) -> Self {
        Self {
            // flags: NotBigU64(v.flags),
            join_timestamp: NotBigU64(v.join_timestamp.as_micros() as u64 / 1000),
        }
    }
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, rename = "ICategoryChannel")]
#[ts(export_to = "bindings/internal/CategoryChannel.ts")]
#[serde(rename_all = "camelCase")]
pub struct CategoryChannel {
    pub id: String,
    #[ts(type = "'Category'")]
    pub kind: ChannelType,
    /// The raw discord channel type id, see `ChannelTypes` for named constants.
    ///
    /// Unlike `kind` this is also meaningful for channel types botloader doesn't know about yet.
    pub kind_id: u8,
    pub flags: ChannelFlags,
    pub name: String,
    pub permission_overwrites: Vec<PermissionOverwrite>,
    pub position: i32,
}

impl TryFrom<twilight_model::channel::Channel> for CategoryChannel {
    type Error = anyhow::Error;

    fn try_from(v: twilight_model::channel::Channel) -> Result<CategoryChannel, anyhow::Error> {
        Ok(Self {
            kind: v.kind.into(),
            kind_id: v.kind.into(),
            flags: v.flags.map(Into::into).unwrap_or_default(),
            id: v.id.to_string(),
            name: v.name.unwrap_or_default(),
            position: v.position.unwrap_or_default(),
            permission_overwrites: v
                .permission_overwrites
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
        })
    }
}

fn empty_thread_meta() -> twilight_model::channel::thread::ThreadMetadata {
    twilight_model::channel::thread::ThreadMetadata {
        archived: false,
        auto_archive_duration: 60u16.into(),
        archive_timestamp: twilight_model::util::Timestamp::from_secs(0).unwrap(),
        create_timestamp: None,
        invitable: None,
        locked: false,
    }
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "IEditChannel",
    export_to = "bindings/internal/EditChannel.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct EditChannel {
    #[ts(optional)]
    #[serde(default)]
    available_tags: Option<Vec<ForumTag>>,

    #[ts(optional)]
    #[serde(default)]
    bitrate: Option<u32>,

    #[ts(optional)]
    #[serde(default)]
    default_forum_layout: Option<ForumLayout>,
    
    #[ts(optional)]
    #[serde(
        deserialize_with = "crate::deserialize_undefined_null_optional_field",
        default
    )]
    default_reaction_emoji: Option<Option<DefaultReaction>>,

    #[ts(optional)]
    #[serde(
        deserialize_with = "crate::deserialize_undefined_null_optional_field",
        default
    )]
    default_sort_order: Option<Option<ForumSortOrder>>,
    
    #[ts(optional)]
    #[serde(default)]
    flags: Option<ChannelFlags>,

    #[ts(optional)]
    #[serde(default)]
    name: Option<String>,

    #[ts(optional)]
    #[serde(default)]
    nsfw: Option<bool>,

    #[ts(optional)]
    #[serde(
        deserialize_with = "crate::deserialize_undefined_null_optional_field",
        default
    )]
    parent_id: Option<Option<String>>,

    #[ts(optional)]
    #[serde(default)]
    permission_overwrites: Option<Vec<PermissionOverwrite>>,

    #[ts(optional)]
    #[serde(default)]
    position: Option<NotBigU64>,

    #[ts(optional)]
    #[serde(default)]
    rate_limit_per_user: Option<u16>,

    #[ts(optional)]
    #[serde(default)]
    topic: Option<String>,

    #[ts(optional)]
    #[serde(default)]
    user_limit: Option<u16>,

    #[ts(optional)]
    #[serde(default)]
    video_quality_mode: Option<VideoQualityMode>,
}

impl EditChannel {
    pub fn apply<'a, 'b, 'c>(
        &'a self,
        available_tags_buf: &'b mut Vec<twilight_model::channel::forum::ForumTag>,
        default_reaction_emoji_buf: &'b mut Option<twilight_model::channel::forum::DefaultReaction>,
        perms_buf: &'b mut Vec<twilight_model::channel::permission_overwrite::PermissionOverwrite>,
        mut req: twilight_http::request::channel::UpdateChannel<'c>,
    ) -> Result<twilight_http::request::channel::UpdateChannel<'c>, ChannelValidationError>
    where
        'a: 'c,
        'b: 'c,
    {
        if let Some(available_tags) = &self.available_tags {
            // TODO: should we error on bad forum tags instead of throwing them away?
            available_tags_buf.extend(available_tags
                    .clone()
                    .into_iter()
                    .filter_map(|v: ForumTag| TryInto::<twilight_model::channel::forum::ForumTag>::try_into(v).ok())
            );
            
            req = req.available_tags(available_tags_buf);
        }
        
        if let Some(bitrate) = &self.bitrate {
            req = req.bitrate(*bitrate);
        }

        if let Some(default_forum_layout) = &self.default_forum_layout {
            req = req.default_forum_layout((*default_forum_layout).into());
        }
        
        if let Some(default_reaction_emoji) = &self.default_reaction_emoji {
            *default_reaction_emoji_buf = match default_reaction_emoji {
                Some(t) => t.clone().try_into().ok(),
                None => None,
            };

            req = req.default_reaction_emoji(default_reaction_emoji_buf.as_ref());
        }

        if let Some(default_sort_order) = &self.default_sort_order {
            req = req.default_sort_order(default_sort_order.map(Into::into));
        }

        if let Some(flags) = &self.flags {
            req = req.flags((*flags).into());
        }

        if let Some(name) = &self.name {
            req = req.name(name);
        }

        if let Some(nsfw) = &self.nsfw {
            req = req.nsfw(*nsfw);
        }

        if let Some(parent_id) = &self.parent_id {
            // TODO: Should we error on invalid ID's?
            let parent_id = parent_id
                .as_ref()
                .and_then(|s| Id::new_checked(s.parse().ok()?));

            req = req.parent_id(parent_id);
        }

        if let Some(permission_overwrites) = &self.permission_overwrites {
            // TODO: should we error on bad overwrites instead of throwing them away?
            perms_buf.extend(
                permission_overwrites
                    .clone()
                    .into_iter()
                    .filter_map(|v| TryInto::<twilight_model::channel::permission_overwrite::PermissionOverwrite>::try_into(v).ok()),
            );

            req = req.permission_overwrites(perms_buf);
        }

        if let Some(position) = &self.position {
            req = req.position(position.0);
        }

        if let Some(rate_limit_per_user) = &self.rate_limit_per_user {
            req = req.rate_limit_per_user(*rate_limit_per_user);
        }

        if let Some(topic) = &self.topic {
            req = req.topic(topic);
        }

        if let Some(user_limit) = &self.user_limit {
            req = req.user_limit(*user_limit);
        }

        if let Some(video_quality_mode) = &self.video_quality_mode {
            req = req.video_quality_mode((*video_quality_mode).into());
        }

        Ok(req)
    }
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "IUpdateThread",
    export_to = "bindings/internal/IUpdateThread.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct UpdateThread {
    pub channel_id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tag_ids: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub archived: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub auto_archive_duration_minutes: Option<u16>,
    
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flags: Option<Option<ChannelFlags>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub invitable: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub locked: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rate_limit_per_user: Option<u16>,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "ICreateChannel",
    export_to = "bindings/internal/ICreateChannel.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CreateChannel {
    pub name: String,

    #[ts(optional)]
    #[serde(default)]
    pub kind: Option<AnyChannelType>,

    #[ts(optional)]
    #[serde(default)]
    available_tags: Option<Vec<ForumTag>>,

    #[ts(optional)]
    #[serde(default)]
    bitrate: Option<u32>,
    
    #[ts(optional)]
    #[serde(default)]
    default_forum_layout: Option<ForumLayout>,
    
    #[ts(optional)]
    #[serde(default)]
    default_reaction_emoji: Option<DefaultReaction>,
    
    #[ts(optional)]
    #[serde(default)]
    default_sort_order: Option<ForumSortOrder>,

    #[ts(optional)]
    #[serde(default)]
    nsfw: Option<bool>,

    #[ts(optional)]
    #[serde(default)]
    parent_id: Option<String>,

    #[ts(optional)]
    #[serde(default)]
    permission_overwrites: Option<Vec<PermissionOverwrite>>,

    #[ts(optional)]
    #[serde(default)]
    position: Option<NotBigU64>,

    #[ts(optional)]
    #[serde(default)]
    rate_limit_per_user: Option<u16>,

    #[ts(optional)]
    #[serde(default)]
    topic: Option<String>,

    #[ts(optional)]
    #[serde(default)]
    user_limit: Option<u16>,
}

impl CreateChannel {
    pub fn apply<'a, 'b, 'c>(
        &'a self,
        available_tags_buf: &'b mut Vec<twilight_model::channel::forum::ForumTag>,
        default_reaction_emoji_buf: &'b mut twilight_model::channel::forum::DefaultReaction,
        perms_buf: &'b mut Vec<twilight_model::channel::permission_overwrite::PermissionOverwrite>,
        mut req: twilight_http::request::guild::CreateGuildChannel<'c>,
    ) -> Result<twilight_http::request::guild::CreateGuildChannel<'c>, ChannelValidationError>
    where
        'a: 'c,
        'b: 'c,
    {
        if let Some(available_tags) = &self.available_tags {
            // TODO: should we error on bad forum tags instead of throwing them away?
            available_tags_buf.extend(available_tags
                    .clone()
                    .into_iter()
                    .filter_map(|v: ForumTag| TryInto::<twilight_model::channel::forum::ForumTag>::try_into(v).ok())
            );
            
            req = req.available_tags(available_tags_buf);
        }

        if let Some(bitrate) = &self.bitrate {
            req = req.bitrate(*bitrate);
        }

        if let Some(default_forum_layout) = &self.default_forum_layout {
            req = req.default_forum_layout((*default_forum_layout).into());
        }

        if let Some(default_reaction_emoji) = &self.default_reaction_emoji {
            if let Ok(emoji) = default_reaction_emoji.clone().try_into() {
                *default_reaction_emoji_buf = emoji;
                req = req.default_reaction_emoji(default_reaction_emoji_buf);
            }
        }
        
        if let Some(default_sort_order) = &self.default_sort_order {
            req = req.default_sort_order((*default_sort_order).into());
        }

        if let Some(nsfw) = &self.nsfw {
            req = req.nsfw(*nsfw);
        }

        if let Some(parent_id) = &self.parent_id {
            // TODO: Should we error on invalid ID's?
            if let Ok(parsed) = parent_id.parse() {
                if let Some(id) = Id::new_checked(parsed) {
                    req = req.parent_id(id);
                }
            }
        }

        if let Some(permission_overwrites) = &self.permission_overwrites {
            // TODO: should we error on bad overwrites instead of throwing them away?
            perms_buf.extend(
                permission_overwrites
                    .clone()
                    .into_iter()
                    .filter_map(|v| TryInto::<twilight_model::channel::permission_overwrite::PermissionOverwrite>::try_into(v).ok()),
            );

            req = req.permission_overwrites(perms_buf);
        }

        if let Some(position) = &self.position {
            req = req.position(position.0);
        }

        if let Some(rate_limit_per_user) = &self.rate_limit_per_user {
            req = req.rate_limit_per_user(*rate_limit_per_user);
        }

        if let Some(topic) = &self.topic {
            req = req.topic(topic);
        }

        if let Some(user_limit) = &self.user_limit {
            req = req.user_limit(*user_limit);
        }

        // conversion only fails for the "Unknown" name, which can't be deserialized
        if let Some(Ok(kind)) = self.kind.map(TryInto::try_into) {
            req = req.kind(kind)
        }

        Ok(req)
    }
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "ICreateThread",
    export_to = "bindings/internal/ICreateThread.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CreateThread {
    pub channel_id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub auto_archive_duration_minutes: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub invitable: Option<bool>,
    pub kind: AnyChannelType,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "ICreateThreadFromMessage",
    export_to = "bindings/internal/ICreateThreadFromMessage.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CreateThreadFromMessage {
    pub channel_id: String,
    pub message_id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub auto_archive_duration_minutes: Option<u16>,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "ICreateForumThread",
    export_to = "bindings/internal/ICreateForumThread.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CreateForumThread {
    pub channel_id: String,
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tag_ids: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub auto_archive_duration_minutes: Option<u16>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rate_limit_per_user: Option<u16>,

    pub message: OpCreateMessageFields,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(
    export,
    rename = "IThreadsListing",
    export_to = "bindings/internal/IThreadsListing.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ThreadsListing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub has_more: Option<bool>,
    pub members: Vec<ThreadMember>,
    pub threads: Vec<GuildChannel>,
}

impl TryFrom<twilight_model::channel::thread::ThreadsListing> for ThreadsListing {
    type Error = anyhow::Error;

    fn try_from(
        value: twilight_model::channel::thread::ThreadsListing,
    ) -> Result<Self, anyhow::Error> {
        Ok(Self {
            has_more: value.has_more,
            members: value.members.into_iter().map(Into::into).collect(),
            threads: value
                .threads
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "IListThreadsRequest",
    export_to = "bindings/internal/IListThreadsRequest.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ListThreadsRequest {
    pub channel_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before: Option<NotBigU64>,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "IListThreadMembersRequest",
    export_to = "bindings/internal/IListThreadMembersRequest.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ListThreadMembersRequest {
    pub channel_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub after_user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub with_member: Option<bool>,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(
    export,
    rename = "IForumThreadResponse",
    export_to = "bindings/internal/IForumThreadResponse.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ForumThreadResponse {
    pub message: Message,
    pub channel: GuildChannel,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(
    export,
    rename = "IEditGuildChannelPosition",
    export_to = "bindings/internal/IEditGuildChannelPosition.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct EditGuildChannelPosition {
    pub channel_id: String,
    pub position: i32,
    // Because of a bug in twilight, i cant enable these yet
    // pub lock_permissions: Option<bool>,
    // pub parent_id: Option<bool>,
}

impl TryFrom<EditGuildChannelPosition> for Position {
    type Error = anyhow::Error;

    fn try_from(value: EditGuildChannelPosition) -> Result<Self, Self::Error> {
        let parsed_channel_id: Id<ChannelMarker> = value.channel_id.parse()?;

        Ok((parsed_channel_id, value.position as u64).into())
    }
}
