import { AttachmentFlags } from "../generated/discord";
import { IAttachment } from "../generated/internal";

export class Attachment {
    contentType: string | null;
    filename: string;
    flags: AttachmentFlags | null;
    height: number | null;
    id: string;
    proxyUrl: string;
    size: number;
    url: string;
    width: number | null;


    /**
     * @internal
     */
    constructor(json: IAttachment) {
        this.contentType = json.contentType;
        this.filename = json.filename;
        this.flags = json.flags;
        this.height = json.height;
        this.id = json.id;
        this.proxyUrl = json.proxyUrl;
        this.size = json.size;
        this.url = json.url;
        this.width = json.width;
    }

    isClip() {
        return this.flags?.isClip === true;
    }

    isThumbnail() {
        return this.flags?.isThumbnail === true;
    }

    isSpoiler() {
        return this.flags?.isSpoiler === true || this.filename.startsWith("SPOILER_");
    }

    isAnimated() {
        return this.flags?.isAnimated === true;
    }

    containsExplicitContent() {
        return this.flags?.containsExplicitContent === true;
    }

    containsGoreContent() {
        return this.flags?.containsGoreContent === true;
    }

    containsSelfHarmContent() {
        return this.flags?.containsSelfHarmContent === true;
    }
}