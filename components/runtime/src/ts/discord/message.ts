import { Attachment } from "./attachment";
import { User, UserMention } from "./user";
import { InteractionMetadata } from "./interaction";
import { MessageSnapshot } from "./snapshot";
import { CreateMessageFields, ICreateThreadFromMessage, createMessage, createPin, createThreadFromMessage, deleteMessage, deletePin, editMessage, getCurrentGuildId } from "./dapi";

import type { ChannelMention } from "../generated/discord";
import type { IComponent } from "../generated/discord";
import type { Embed } from "../generated/discord";
import type { MessageActivity } from "../generated/discord";
import type { MessageApplication } from "../generated/discord";
import type { MessageFlags } from "../generated/discord";
import type { MessageReaction } from "../generated/discord";
import type { MessageReference } from "../generated/discord";
import type { MessageType } from "../generated/discord";
import type { PartialMember } from "../generated/discord";

import type { IMessage } from "../generated/internal";

/**
 * Raw discord message type ids, for use with `kindId` fields.
 */
export const MessageTypes = {
    Regular: 0,
    RecipientAdd: 1,
    RecipientRemove: 2,
    Call: 3,
    ChannelNameChange: 4,
    ChannelIconChange: 5,
    ChannelMessagePinned: 6,
    GuildMemberJoin: 7,
    UserPremiumSub: 8,
    UserPremiumSubTier1: 9,
    UserPremiumSubTier2: 10,
    UserPremiumSubTier3: 11,
    ChannelFollowAdd: 12,
    GuildDiscoveryDisqualified: 14,
    GuildDiscoveryRequalified: 15,
    GuildDiscoveryGracePeriodInitialWarning: 16,
    GuildDiscoveryGracePeriodFinalWarning: 17,
    ThreadCreated: 18,
    Reply: 19,
    ChatInputCommand: 20,
    ThreadStarterMessage: 21,
    GuildInviteReminder: 22,
    ContextMenuCommand: 23,
    AutoModerationAction: 24,
    RoleSubscriptionPurchase: 25,
    InteractionPremiumUpsell: 26,
    StageStart: 27,
    StageEnd: 28,
    StageSpeaker: 29,
    StageTopic: 31,
    GuildApplicationPremiumSubscription: 32,
    GuildIncidentAlertModeEnabled: 36,
    GuildIncidentAlertModeDisabled: 37,
    GuildIncidentReportRaid: 38,
    GuildIncidentReportRaidFalseAlarm: 39,
    PurchaseNotification: 44,
    PollResult: 46,
} as const satisfies Record<Exclude<MessageType, "Unknown">, number>;

export class Message {
    activity: MessageActivity | null;
    application: MessageApplication | null;
    attachments: Attachment[];
    author: User;
    channelId: string;
    components: IComponent[];
    content: string;
    editedTimestamp: number | null;
    embeds: Embed[];
    flags: MessageFlags | null;
    guildId: string;
    id: string;
    interactionMetadata: InteractionMetadata | null;
    kind: MessageType;
    /**
     * The raw discord message type id, compare against {@link MessageTypes}.
     *
     * Unlike {@link kind} this is also meaningful for message types botloader doesn't have a name for yet.
     */
    kindId: number;
    member: PartialMember | null;
    mentionChannels: ChannelMention[];
    mentionEveryone: boolean;
    mentionRoles: string[];
    mentions: UserMention[];
    messageSnapshots: MessageSnapshot[];
    pinned: boolean;
    reactions: MessageReaction[];
    reference: MessageReference | null;
    referencedMessage: Message | null;
    timestamp: number;
    tts: boolean;
    webhookId: string | null;

    /**
     * @internal
     */
    constructor(json: IMessage) {
        this.activity = json.activity;
        this.application = json.application;
        this.attachments = json.attachments.map(v => new Attachment(v));
        this.author = new User(json.author);
        this.channelId = json.channelId;
        this.components = json.components;
        this.content = json.content;
        this.editedTimestamp = json.editedTimestamp;
        this.embeds = json.embeds;
        this.flags = json.flags;
        this.guildId = json.guildId ?? getCurrentGuildId();
        this.id = json.id;
        this.interactionMetadata = json.interactionMetadata ? new InteractionMetadata(json.interactionMetadata) : null;
        this.kind = json.kind;
        this.kindId = json.kindId;
        this.member = json.member;
        this.mentionChannels = json.mentionChannels;
        this.mentionEveryone = json.mentionEveryone;
        this.mentionRoles = json.mentionRoles;
        this.mentions = json.mentions.map(v => new UserMention(v));
        this.messageSnapshots = json.messageSnapshots.map(v => new MessageSnapshot(v));
        this.pinned = json.pinned;
        this.reactions = json.reactions;
        this.reference = json.reference;
        this.referencedMessage = json.referencedMessage ? new Message(json.referencedMessage) : null;
        this.timestamp = json.timestamp;
        this.tts = json.tts;
        this.webhookId = json.webhookId;


    }

    hyperlink() {
        return `https://discord.com/channels/${this.guildId}/${this.channelId}/${this.id}`
    }

    pin() {
        return createPin(this.channelId, this.id);
    }

    unPin() {
        return deletePin(this.channelId, this.id);
    }

    delete() {
        return deleteMessage(this.channelId, this.id);
    }

    edit(fields: CreateMessageFields) {
        return editMessage(this.channelId, this.id, fields);
    }

    forward(channelId: string) {
        return createMessage(channelId, {
            forward: {
                channelId: this.channelId,
                messageId: this.id
            }
        });
    }

    createThread(fields: Omit<ICreateThreadFromMessage, "messageId" | "channelId">) {
        return createThreadFromMessage({
            ...fields,
            channelId: this.channelId,
            messageId: this.id,
        })
    }
}
