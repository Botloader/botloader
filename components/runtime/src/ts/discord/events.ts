import { Attachment } from "./attachment";
import { Member } from "./member";
import { User, UserMention } from "./user";

import type { ReactionType } from "../generated/discord";
import type { Embed } from "../generated/discord";
import type { MessageType } from "../generated/discord";

import type { IEventMessageUpdate } from "../generated/internal";
import type { IEventMessageReactionAdd } from "../generated/internal";
import type { IEventMemberRemove } from "../generated/internal";
import type { IEventInviteCreate } from "../generated/internal";
import type { IEventInviteDelete } from "../generated/internal";
import type { IInviteTargetUser } from "../generated/discord";
import type { InviteTargetType } from "../generated/discord";
import type { IEventVoiceStateUpdate } from "../generated/internal";
import type { IVoiceState } from "../generated/internal";
import { IEventThreadListSync } from "../generated/internal";
import { Thread, ThreadMember, threadChannelFromInternal } from "./channel";
import { IEventThreadMembersUpdate } from "../generated/internal";

export class EventMessageReactionAdd {
    channelId: string;
    messageId: string;
    emoji: ReactionType;
    member: Member;
    userId: string;

    /** 
     * @internal 
     */
    constructor(json: IEventMessageReactionAdd) {
        this.channelId = json.channelId;
        this.messageId = json.messageId;
        this.emoji = json.emoji;
        this.member = new Member(json.member);
        this.userId = json.userId;
    }
}

export class EventMessageUpdate {
    attachments?: Attachment[];
    author?: User
    channelId: string;
    content: string | null;
    editedTimestamp?: number;
    embeds?: Embed[];
    guildId?: string;
    id: string;
    kind?: MessageType;
    /**
     * The raw discord message type id, compare against {@link MessageTypes}.
     *
     * Unlike {@link kind} this is also meaningful for message types botloader doesn't have a name for yet.
     */
    kindId?: number;
    mentionEveryone?: boolean;
    mentionRoles?: string[];
    mentions?: UserMention[];
    pinned?: boolean;
    timestamp?: number;
    tts?: boolean;


    /** 
     * @internal 
     */
    constructor(json: IEventMessageUpdate) {
        this.attachments = json.attachments?.map(v => new Attachment(v));
        this.author = json.author ? new User(json.author) : undefined;
        this.channelId = json.channelId;
        this.content = json.content;
        this.editedTimestamp = json.editedTimestamp;
        this.embeds = json.embeds;
        this.guildId = json.guildId;
        this.id = json.id;
        this.kind = json.kind;
        this.kindId = json.kindId;
        this.mentionEveryone = json.mentionEveryone;
        this.mentionRoles = json.mentionRoles;
        this.mentions = json.mentions?.map(v => new UserMention(v));
        this.pinned = json.pinned;
        this.timestamp = json.timestamp;
        this.tts = json.tts;
    }
}


export class EventMemberRemove {
    guildId: string;
    user: User;

    /** 
     * @internal 
     */
    constructor(json: IEventMemberRemove) {
        this.guildId = json.guildId;
        this.user = new User(json.user);
    }
}

export class EventInviteCreate {
    channelId: string;
    code: string;
    createdAt: number;
    inviter?: User;
    maxAge: number;
    maxUses: number;
    targetUserType?: InviteTargetType;
    targetUser?: IInviteTargetUser;
    temporary: boolean;
    uses: number;

    /** 
    * @internal 
    */
    constructor(json: IEventInviteCreate) {
        this.channelId = json.channelId
        this.code = json.code
        this.createdAt = json.createdAt
        this.inviter = json.inviter && new User(json.inviter)
        this.maxAge = json.maxAge
        this.maxUses = json.maxUses
        this.targetUserType = json.targetUserType
        this.targetUser = json.targetUser
        this.temporary = json.temporary
        this.uses = json.uses
    }
}



export class EventInviteDelete {
    channelId: string;
    code: string;


    /** 
    * @internal 
    */
    constructor(json: IEventInviteDelete) {
        this.channelId = json.channelId
        this.code = json.code
    }
}

export class VoiceState {
    channelId: string | null;
    deaf: boolean;
    member?: Member;
    mute: boolean;
    selfDeaf: boolean;
    selfMute: boolean;
    selfStream: boolean;
    selfVideo: boolean;
    sessionId: string;
    suppress: boolean;
    userId: string;
    requestToSpeakTimestamp: number | null;

    /** 
    * @internal 
    */
    constructor(json: IVoiceState) {
        this.channelId = json.channelId
        this.deaf = json.deaf
        this.mute = json.mute
        this.selfDeaf = json.selfDeaf
        this.selfMute = json.selfMute
        this.selfStream = json.selfStream
        this.selfVideo = json.selfVideo
        this.sessionId = json.sessionId
        this.suppress = json.suppress
        this.userId = json.userId
        this.requestToSpeakTimestamp = json.requestToSpeakTimestamp

        if (json.member) {
            this.member = new Member(json.member)
        }
    }
}

export class EventVoiceStateUpdate extends VoiceState {
    oldState?: VoiceState

    /** 
    * @internal 
    */
    constructor(json: IEventVoiceStateUpdate) {
        super(json.new)

        if (json.old) {
            this.oldState = new VoiceState(json.old)
            this.oldState.member = this.member
        }
    }
}

export class EventThreadListSync {
    channelIds: string[];

    members: ThreadMember[];
    threads: Thread[];


    /** 
    * @internal 
    */
    constructor(json: IEventThreadListSync) {
        this.channelIds = json.channelIds

        this.members = json.members.map(v => new ThreadMember(v))
        this.threads = json.threads.map(v => threadChannelFromInternal(v))
    }
}

export class EventThreadMembersUpdate {
    id: string;
    addedMembers: ThreadMember[];
    memberCount: number;
    removedMemberIds: string[];


    /** 
     * @internal 
     */
    constructor(json: IEventThreadMembersUpdate) {
        this.id = json.id
        this.addedMembers = json.addedMembers.map(v => new ThreadMember(v))
        this.memberCount = json.memberCount
        this.removedMemberIds = json.removedMemberIds
    }
}

export interface EventWebhooksUpdate {
    channelId: string,
}