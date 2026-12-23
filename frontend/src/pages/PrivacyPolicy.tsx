export function PrivacyPolicyPage() {
    return <div className="privacy-policy page-wrapper">
        <h1>Privacy Policy</h1>
        <p>Last updated: December 9, 2026</p>
        <p>This Privacy Policy explains what data Botloader (&quot;we&quot;, &quot;us&quot;) collects when you use the
            Botloader website at <a href="https://botloader.io">https://botloader.io</a> and the Botloader Discord bot
            (together, the &quot;Service&quot;), how that data is used, how long it is kept, and how you can have it
            deleted.</p>

        <h1>How Botloader works</h1>
        <p>Botloader is a programmable Discord bot. Administrators of a Discord server (&quot;guild&quot;) add the bot
            and then choose which scripts run in their server, either scripts they write themselves or plugins published by
            other Botloader users. Those scripts react to events in the server, such as messages being sent or members
            joining, and decide what the bot does.</p>
        <p>This means there are two kinds of data processing:</p>
        <ul>
            <li><strong>Processing by Botloader itself</strong>, which is what we need to run the Service. This is
                described in the sections below.</li>
            <li><strong>Processing by the scripts a server has enabled</strong>, which is decided by that server's
                administrators and the authors of the scripts they use. See &quot;Data handled by scripts&quot; below.</li>
        </ul>

        <h1>Data we collect</h1>
        <h2>If you log in to the website</h2>
        <p>When you log in with Discord, we request the <code>identify</code> and <code>guilds</code> scopes and store:</p>
        <ul>
            <li>Your Discord user ID, username and avatar.</li>
            <li>The Discord access and refresh tokens needed to keep you logged in and list the servers you can manage.</li>
            <li>Login sessions for the website.</li>
            <li>Plugins you publish, and any images you upload for them.</li>
            <li>If you buy premium: your premium subscriptions and a customer reference at our payment provider (Stripe).
                Payment details such as card numbers and your email address are handled by Stripe and are not stored by
                us.</li>
        </ul>
        <p>We do not request or store your email address from Discord.</p>

        <h2>Servers the bot is in</h2>
        <p>For each server the bot is added to, we store the server's ID, name, icon and owner's user ID, the scripts and
            plugins enabled in it, and the server's Botloader settings.</p>

        <h2>Messages and members</h2>
        <p>To deliver events to scripts, the bot receives messages, member information (such as user IDs, usernames,
            nicknames and roles) and other events from the servers it is in. Botloader keeps this data in memory only, for
            as long as needed to run the bot, and does not write message content or member data to its own databases.</p>

        <h2>Technical logs</h2>
        <p>Our servers keep technical logs (such as errors and request logs) to operate and secure the Service. These are
            kept for a limited time and are not used for any other purpose.</p>

        <h1>Data handled by scripts</h1>
        <p>Scripts enabled in a server can receive message content and member data from that server. Scripts can also:</p>
        <ul>
            <li>Save data in Botloader's script storage (for example, levels, warnings or settings). This data is stored on
                our servers and belongs to the server it was created in.</li>
            <li>Send data to external websites using Botloader's HTTP features.</li>
        </ul>
        <p>What a script stores or sends is decided by the server's administrators and the script's author, not by us. If
            you have questions about how a particular server uses your data, contact that server's administrators. All script
            authors must follow our <a href="/tos">Terms of Service</a> and Discord's Developer Terms of Service and Developer
            Policy, and we may disable scripts or plugins that do not.</p>

        <h1>How we use data</h1>
        <p>We use the data above only to provide, maintain, secure and support the Service, and to handle premium
            subscriptions. We may contact you through Discord about urgent matters regarding your account or a server you
            manage. We never contact you for marketing.</p>
        <p>We do not:</p>
        <ul>
            <li>sell, rent or share data obtained from Discord with third parties, except as described under
                &quot;Service providers&quot; and &quot;Legal requirements&quot; below;</li>
            <li>use data for advertising or marketing;</li>
            <li>use message content or any other data from Discord to train machine learning or AI models.</li>
        </ul>

        <h2>Service providers</h2>
        <p>We use a small number of providers to run the Service, such as our hosting provider and Stripe for payments.
            They process data only on our behalf and only as needed to provide their services to us.</p>

        <h2>Legal requirements</h2>
        <p>We may disclose data if required to do so by law, or where we believe in good faith that this is necessary to
            protect the safety of users or the public, or to protect the Service against abuse.</p>

        <h1>How long we keep data</h1>
        <ul>
            <li><strong>Server data:</strong> When the bot is removed from a server, all data for that server is deleted 30
                days after the removal. This includes the server's details, its scripts, settings and plugin subscriptions,
                and all data its scripts saved in script storage. The 30 days allow a server that removed the bot by mistake
                to add it back without losing its setup.</li>
            <li><strong>Data in memory:</strong> Message and member data held in memory is discarded when no longer needed
                and is not written to disk.</li>
            <li><strong>Website accounts:</strong> Account data is kept while you use the Service and is deleted on request
                (see below).</li>
        </ul>

        <h1>Security</h1>
        <p>Our databases are stored on encrypted disks, and access to our systems is restricted to the people who operate
            the Service. No method of storing or transmitting data is completely secure, but we take reasonable measures to
            protect your data.</p>

        <h1>Your rights and deleting your data</h1>
        <p>You can ask us to access, correct or delete your data by emailing <a
            href="mailto:contact@botloader.io">contact@botloader.io</a>. We respond within 30 days.</p>
        <ul>
            <li><strong>Server administrators</strong> can delete everything for their server immediately by removing the
                scripts and the bot from their server, or ask us to delete it sooner than 30 days.</li>
            <li><strong>Website users</strong> can ask us to delete their account, including published plugins and login
                tokens.</li>
            <li><strong>Server members</strong>: Botloader does not store message content or member data itself. Data that a
                server's scripts saved about you is controlled by that server's administrators, so please contact them first.
                If you cannot resolve it with them, contact us and we will help.</li>
        </ul>
        <p>Depending on where you live, you may also have the right to complain to your local data protection authority.</p>

        <h1>Children</h1>
        <p>The Service is not intended for anyone under 13, or under the minimum age to use Discord in their country. If you
            believe a child has provided us with personal data, contact us and we will delete it.</p>

        <h1>Changes to this Privacy Policy</h1>
        <p>We may update this Privacy Policy from time to time. We will post the new version on this page and update the
            &quot;Last updated&quot; date above. For significant changes, we will also post a notice on the website.</p>

        <h1>Contact us</h1>
        <p>If you have any questions about this Privacy Policy, contact us by email at <a
            href="mailto:contact@botloader.io">contact@botloader.io</a>.</p>
    </div>
}
