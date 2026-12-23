import { Member } from "./member";

import type { IPermissionOverwrite } from "../generated/discord";
import type { ThreadMetadata } from "../generated/discord";
import type { VideoQualityMode } from "../generated/discord";
import type { ChannelType } from "../generated/discord";
import type { ChannelFlags } from "../generated/discord";
import type { ForumLayout } from "../generated/discord";
import type { ForumSortOrder } from "../generated/discord";

import type { InternalGuildChannel } from "../generated/internal";
import type { IPrivateThread } from "../generated/internal";
import type { IThreadMember } from "../generated/internal";
import type { IPublicThread } from "../generated/internal";
import type { ICategoryChannel } from "../generated/internal";
import type { INewsThread } from "../generated/internal";
import type { ITextChannel } from "../generated/internal";
import type { IVoiceChannel } from "../generated/internal";
import type { IUnknownChannel } from "../generated/internal";
import type { ISelfThreadMember } from "../generated/internal";
import type { IDefaultReaction } from "../generated/internal";
import type { IForumTag } from "../generated/internal";
import { ICreateForumThread, ICreateStandaloneThread, ICreateThreadFromMessage, IEditThread, addThreadMember, createForumThread, createStandaloneThread, createThreadFromMessage, createTypingTrigger, editChannel, editThread, getPins, removeThreadMember } from "./dapi";

/**
 * Raw discord channel type ids, for use with `kindId` fields and anywhere a channel type is accepted.
 *
 * Channel types not listed here can still be used by passing the raw number.
 */
export const ChannelTypes = {
    Text: 0,
    Voice: 2,
    Category: 4,
    News: 5,
    NewsThread: 10,
    PublicThread: 11,
    PrivateThread: 12,
    StageVoice: 13,
    GuildDirectory: 14,
    Forum: 15,
    Media: 16,
} as const satisfies Record<Exclude<ChannelType, "Unknown">, number>;

export type GuildChannel =
    | CategoryChannel
    | NewsThread
    | PrivateThread
    | PublicThread
    | TextChannel
    | VoiceChannel
    | UnknownChannel;


/**
 * @internal
 */
export function guildChannelFromInternal(json: InternalGuildChannel): GuildChannel {
    if (json.kind === "Voice" || json.kind === "StageVoice") {
        return new VoiceChannel(json);
    } else if (json.kind === "Text" || json.kind === "News" || json.kind === "GuildDirectory") {
        return new TextChannel(json);
    } else if (json.kind === "Forum" || json.kind === "Media") {
        return new ForumChannel(json);
    } else if (json.kind === "Category") {
        return new CategoryChannel(json);
    } else if (json.kind === "NewsThread") {
        return new NewsThread(json);
    } else if (json.kind === "PrivateThread") {
        return new PrivateThread(json);
    } else if (json.kind === "PublicThread") {
        return new PublicThread(json);
    } else {
        return new UnknownChannel(json as IUnknownChannel);
    }
}

export function threadChannelFromInternal(json: InternalGuildChannel): Thread {
    const channel = guildChannelFromInternal(json)
    if (channel.isThread()) {
        return channel
    } else {
        throw new Error(`Channel is not thread: id: ${json.id}, kind: ${JSON.stringify(json.kind)}`)
    }
}

export abstract class BaseChannel {
    id: string;
    kind: ChannelType;

    /**
     * The raw discord channel type id, compare against {@link ChannelTypes}.
     *
     * Unlike {@link kind} this is also meaningful for channel types botloader doesn't have a name for yet.
     *
     * @example
     * ```ts
     * if (channel.kindId === ChannelTypes.Forum) {
     *     // ...
     * }
     * ```
     */
    kindId: number;

    /**
     * Channel flags, e.g whether this channel is a spoiler channel, a pinned forum post,
     * or if its metadata was obfuscated because the bot can't view it.
     */
    flags: ChannelFlags;

    name: string;
    permissionOverwrites: IPermissionOverwrite[];

    /**
     * @internal
     */
    constructor(json: InternalGuildChannel) {
        this.id = json.id;
        this.kind = json.kind;
        this.kindId = json.kindId;
        this.flags = json.flags;
        if ('name' in json) {
            this.name = json.name;
        } else {
            this.name = ""
        }

        if ('permissionOverwrites' in json) {
            this.permissionOverwrites = json.permissionOverwrites
        } else {
            this.permissionOverwrites = []
        }

    }

    isCategoryChannel(): this is CategoryChannel {
        return this instanceof CategoryChannel;
    }

    isNewsThread(): this is NewsThread {
        return this instanceof NewsThread;
    }

    isPrivateThread(): this is PrivateThread {
        return this instanceof PrivateThread;
    }

    isPublicThread(): this is PublicThread {
        return this instanceof PublicThread;
    }

    isThread(): this is Thread {
        return this instanceof Thread;
    }

    isTextChannel(): this is TextChannel {
        return this instanceof TextChannel;
    }

    isForumChannel(): this is ForumChannel {
        return this instanceof ForumChannel;
    }

    isVoiceChannel(): this is VoiceChannel {
        return this instanceof VoiceChannel;
    }

    isAnyThread(): this is (NewsThread | PrivateThread | PublicThread) {
        return this.isThread()
    }

    pins() {
        return getPins(this.id);
    }

    createTypingTrigger() {
        return createTypingTrigger(this.id);
    }

    /**
     * Update the channel flags and preserve the existing flags as they already are.
     * 
     * @param updatedFlags Updated flags
     */
    updateFlags(updatedFlags: ChannelFlags) {
        return editChannel(this.id, {flags: {...this.flags, ...updatedFlags}});
    }
}

/**
 * A channel of a type botloader doesn't know about yet (e.g a new channel type discord added).
 *
 * `kind` will be `"Unknown"`, use {@link BaseChannel.kindId} to tell what type of channel it is.
 */
export class UnknownChannel extends BaseChannel {
    kind: "Unknown" = "Unknown";
    parentId: string | null;
    position: number | null;

    /**
     * @internal
     */
    constructor(json: IUnknownChannel) {
        super(json);
        this.parentId = json.parentId;
        this.position = json.position;
    }
}

export class CategoryChannel extends BaseChannel {
    kind: "Category" = "Category";
    position: number;

    /**
     * @internal
     */
    constructor(json: ICategoryChannel) {
        super(json);

        this.position = json.position;
    }
}

export class TextChannel extends BaseChannel {
    kind: "Text" | "News" | "Forum" | "Media" | "GuildDirectory";
    lastPinTimestamp: number | null;
    nsfw: boolean;
    parentId: string | null;
    position: number;
    rateLimitPerUser: number | null;
    topic: string | null;

    /**
     * @internal
     */
    constructor(json: ITextChannel) {
        super(json);

        this.kind = json.kind;
        this.lastPinTimestamp = json.lastPinTimestamp;
        this.nsfw = json.nsfw;
        this.parentId = json.parentId;
        this.position = json.position;
        this.rateLimitPerUser = json.rateLimitPerUser;
        this.topic = json.topic;
    }

    createForumThread(fields: Omit<ICreateForumThread, "channelId">) {
        if (this.kind !== "Forum") {
            throw new Error(`This channel is not a forum: ${this.id}`)
        }

        return createForumThread({
            ...fields,
            channelId: this.id,
        })
    }

    createStandaloneThread(fields: Omit<ICreateStandaloneThread, "channelId">) {
        if (this.kind === "Forum") {
            throw new Error(`This channel is a forum: ${this.id}`)
        }

        return createStandaloneThread({
            ...fields,
            channelId: this.id,
        })
    }

    createThreadFromMessage(fields: Omit<ICreateThreadFromMessage, "channelId">) {
        if (this.kind === "Forum") {
            throw new Error(`This channel is a forum: ${this.id}`)
        }

        return createThreadFromMessage({
            ...fields,
            channelId: this.id
        })
    }
}

export class ForumChannel extends TextChannel {
    kind: "Forum" | "Media";
    availableTags: ForumTag[];
    defaultForumLayout: ForumLayout | null;
    defaultReactionEmoji: DefaultReaction | null;
    defaultSortOrder: ForumSortOrder | null;
    defaultThreadRateLimitPerUser: number | null;

    /**
     * @internal
     */
    constructor(json: ITextChannel) {
        super(json);

        this.kind = json.kind as "Forum" | "Media";
        this.availableTags = json.availableTags?.map((tag) => ForumTag.fromInternal(tag)) ?? [];
        this.defaultForumLayout = json.defaultForumLayout;
        this.defaultReactionEmoji = json.defaultReactionEmoji ?
                                        DefaultReaction.fromInternal(json.defaultReactionEmoji) :
                                        null;
        this.defaultSortOrder = json.defaultSortOrder;
        this.defaultThreadRateLimitPerUser = json.defaultThreadRateLimitPerUser;
    }

    createTag(tag: ForumTag) {
        return editChannel(this.id, {availableTags: [...this.availableTags, tag]}) as Promise<ForumChannel>;
    }

    async createAndRetrieveTag(tag: ForumTag) {
        const tagIndex = this.availableTags.length;
        const channel = await this.createTag(tag);
        // Is this even needed?
        if (channel.availableTags.length <= tagIndex) {
            throw new Error(`Failed to create a new tag in forum: ${this.id}`)
        }

        return channel.availableTags[tagIndex];
    }

    async deleteTag(tagId: string) {
        // Find the tag
        const tagIndex = this.availableTags.findIndex(t => t.id === tagId)
        if (tagIndex === -1) {
            return this;
        }

        return editChannel(this.id, {availableTags: this.availableTags.toSpliced(tagIndex, 1)}) as Promise<ForumChannel>;
    }
}

export type AutoArchiveMinutes = 60 | 1440 | 4320 | 10080

export abstract class Thread extends BaseChannel {
    defaultAutoArchiveDurationMinutes: AutoArchiveMinutes | null;
    kind: "NewsThread" | "PrivateThread" | "PublicThread";
    member: SelfThreadMember | null;
    memberCount: number;
    messageCount: number;
    ownerId: string | null;
    parentId: string | null;
    rateLimitPerUser: number | null;
    threadMetadata: ThreadMetadata;

    constructor(json: IPrivateThread | INewsThread | IPublicThread) {
        super(json)

        this.defaultAutoArchiveDurationMinutes = json.defaultAutoArchiveDurationMinutes as any
        this.kind = json.kind
        this.member = json.member
        this.memberCount = json.memberCount
        this.messageCount = json.messageCount
        this.ownerId = json.ownerId
        this.parentId = json.parentId
        this.rateLimitPerUser = json.rateLimitPerUser
        this.threadMetadata = json.threadMetadata
    }

    async edit(fields: Omit<IEditThread, "channelId">): Promise<Thread> {
        return await editThread({
            ...fields,
            channelId: this.id,
        })
    }

    addMemberToThread(userId: string) {
        return addThreadMember(this.id, userId)
    }

    removeMemberFromThread(userId: string) {
        return removeThreadMember(this.id, userId)
    }

    archive() {
        return this.edit({
            archived: true,
        })
    }

    unArchive() {
        return this.edit({
            archived: false,
        })
    }

    lock() {
        return this.edit({
            locked: true,
        })
    }

    unlock() {
        return this.edit({
            locked: false,
        })
    }
}


export class PrivateThread extends Thread {
    kind: "PrivateThread" = "PrivateThread";
    invitable: boolean | null;

    /**
     * @internal
     */
    constructor(json: IPrivateThread) {
        super(json);

        this.invitable = json.invitable;
    }
}

export class PublicThread extends Thread {
    kind: "PublicThread" = "PublicThread";
    appliedTags: string[];

    /**
     * @internal
     */
    constructor(json: IPublicThread) {
        super(json);
        this.appliedTags = json.appliedTags;
    }

    pin() {
        return this.edit({
            flags: { ...this.flags, pinned: true }
        }) as Promise<PublicThread>;
    }

    unpin() {
        return this.edit({
            flags: { ...this.flags, pinned: false }
        }) as Promise<PublicThread>;
    }
}

export class NewsThread extends BaseChannel {
    kind: "NewsThread" = "NewsThread";

    /**
     * @internal
     */
    constructor(json: INewsThread) {
        super(json);
    }
}

export class VoiceChannel extends BaseChannel {
    bitrate: number;
    kind: "Voice" | "StageVoice";
    parentId: string | null;
    position: number;
    rtcRegion: string | null;
    userLimit: number | null;
    videoQualityMode: VideoQualityMode | null;

    /**
     * @internal
     */
    constructor(json: IVoiceChannel) {
        super(json);

        this.bitrate = json.bitrate;
        this.kind = json.kind;
        this.parentId = json.parentId;
        this.position = json.position;
        this.rtcRegion = json.rtcRegion;
        this.userLimit = json.userLimit;
        this.videoQualityMode = json.videoQualityMode;
    }
}

export class DefaultReaction implements IDefaultReaction
{
    emojiId: string | null = null;
    emojiName: string | null = null;

    /**
     * @internal
     */
    static fromInternal(data: IDefaultReaction) {
        const defaultReaction = new DefaultReaction();
        defaultReaction.emojiId = data.emojiId;
        defaultReaction.emojiName = data.emojiName;
        return defaultReaction;
    }

    setEmojiId(emojiId: string | null) {
        this.emojiId = emojiId;
        this.emojiName = null;
        return this;
    }

    setEmojiName(emojiName: string | null) {
        this.emojiName = emojiName;
        this.emojiId = null;
        return this;
    }
}

export class ForumTag implements IForumTag {
    id: string;
    name: string;
    moderated: boolean;
    emojiId: string | null = null;
    emojiName: string | null = null;

    constructor(id: string | null, name: string, moderated: boolean) {
        this.id = id ?? "0";
        this.name = name;
        this.moderated = moderated;
    }
    
    /**
     * @internal
     */
    static fromInternal(data: IForumTag) {
        const tag = new ForumTag(data.id, data.name, data.moderated);
        tag.emojiId = data.emojiId;
        tag.emojiName = data.emojiName;
        return tag;
    }

    setEmojiId(emojiId: string | null) {
        this.emojiId = emojiId;
        this.emojiName = null;
        return this;
    }

    setEmojiName(emojiName: string | null) {
        this.emojiName = emojiName;
        this.emojiId = null;
        return this;
    }
}

export class SelfThreadMember {
    /**
     * When this use joined the thread, in unix milliseconds time
     */
    joinTimestamp: number;

    /**
     * @internal
     */
    constructor(json: ISelfThreadMember) {
        this.joinTimestamp = json.joinTimestamp;
    }
}

export class ThreadMember extends SelfThreadMember {
    id: string | null;
    member: Member | null;
    userId: string | null;

    /**
     * @internal
     */
    constructor(json: IThreadMember) {
        super(json)
        this.id = json.id;
        this.member = json.member ? new Member(json.member) : null;
        this.userId = json.userId;
    }
}
