//! Sample data taken verbatim from the live captures c35-c39 and c48-c49.
//! These are the exact strings visible in the screenshots, so the screens
//! render exactly what Freddy saw. Live data replaces these structs later.

/// One Feed unit, fields as probed live in p15 (PROBE-RESULTS.xml).
#[derive(Clone, Debug)]
pub struct FeedPost {
    /// Short label above the title, e.g. the kicker.
    pub kicker: &'static str,
    /// Category of the unit.
    pub category: &'static str,
    /// Headline.
    pub title: &'static str,
    /// Body text. The source name inside the body renders as a blue link.
    pub body: &'static str,
    /// The source name inside the body, rendered as a blue link.
    pub source: &'static str,
    /// The real URL the source name links to (fix pass 13, #2/#33).
    /// Never "#": the link renders this URL. Sample values verified
    /// Dec 6, 2026: the narrator listing is the live Backstage call,
    /// DirectSubmit is the current home of NYCastings. Live feed data
    /// carries the listing URL per post.
    pub source_url: &'static str,
    /// Icon key shown at the left of the title, rendered as inline SVG
    /// by `FeedIcon` in feed.rs ("mic" or "film"); no emoji.
    pub icon: &'static str,
    /// Deadline card, present when the unit has a deadline.
    pub deadline: Option<Deadline>,
    /// Age label at the right of the action row, e.g. "14m".
    pub age: &'static str,
}

/// The deadline card inside a Feed post, capture c36.
#[derive(Clone, Debug)]
pub struct Deadline {
    /// Month abbreviation on the calendar chip, e.g. "Dec".
    pub month: &'static str,
    /// Day number on the calendar chip, e.g. "8".
    pub day: &'static str,
    /// Weekday on the calendar chip, e.g. "Tue".
    pub weekday: &'static str,
    /// Card heading, e.g. "Audition deadline".
    pub heading: &'static str,
    /// Card instruction line.
    pub instruction: &'static str,
    /// Countdown line, rendered in pink, e.g. "in 3 days".
    pub countdown: &'static str,
    /// Time line, e.g. "12:00 PM".
    pub time: &'static str,
}

/// The Feed prompt, capture c35. The prompt pill on the Feed screen wraps
/// this text onto multiple lines so the whole prompt stays readable
/// inside the column.
pub const FEED_PROMPT: &str =
    "Make me a feed only about available voice acting roles. The specific projects.";

/// The first post on the Feed, capture c36.
pub const POST_NARRATOR: FeedPost = FeedPost {
    kicker: "",
    category: "Commercial",
    title: "Submit application for AI company narrator role December 8",
    body: " is paying $500 flat for one narrator to carry its two-minute launch film for an AI company, with submissions closing December 8, 2026. The picture is photoreal AI-generated footage, while the listing calls the narration 100% human and the heart of the film.",
    source: "Big Ma Pictures",
    source_url: "https://www.backstage.com/casting/ai-companys-brand-launch-film-narratorvo-3348997/",
    icon: "mic",
    deadline: Some(Deadline {
        month: "Dec",
        day: "8",
        weekday: "Tue",
        heading: "Audition deadline",
        instruction: "Send your narration audition before submissions close",
        countdown: "in 3 days",
        time: "12:00 PM",
    }),
    age: "14m",
};

/// The second post on the Feed, capture c36 (partially visible).
pub const POST_ALL_TOGETHER_NOW: FeedPost = FeedPost {
    kicker: "",
    category: "Animation",
    title: "Check fit and draft note for All Together Now casting",
    body: " posted a rush call for the animated children's show All Together Now!, open to adult actors.",
    source: "DirectSubmit / NYCastings",
    source_url: "https://directsubmit.nycastings.com/",
    icon: "film",
    deadline: None,
    age: "14m",
};

/// All sample posts, in the order they appear on the Feed.
pub const SAMPLE_POSTS: &[FeedPost] = &[POST_NARRATOR, POST_ALL_TOGETHER_NOW];

/// One row in the side panel TABS section, capture c37.
#[derive(Clone, Debug)]
pub struct TabRow {
    pub label: &'static str,
    pub icon: &'static str,
}

/// The five tabs, in order. Chat is first and cannot be moved or removed.
pub const TABS: &[TabRow] = &[
    TabRow {
        label: "Main chat",
        icon: "💬",
    },
    TabRow {
        label: "Feed",
        icon: "📰",
    },
    TabRow {
        label: "Ideas",
        icon: "💡",
    },
    TabRow {
        label: "Goals",
        icon: "✅",
    },
    TabRow {
        label: "Library",
        icon: "🗂️",
    },
];

/// One space row in the side panel, captures c37-c39.
#[derive(Clone, Debug)]
pub struct SpaceRow {
    pub label: &'static str,
    pub icon: &'static str,
}

/// Spaces in the order shown. No SPACES heading is visible in the capture;
/// the spaces follow the Connectors row directly.
pub const SPACES: &[SpaceRow] = &[
    SpaceRow {
        label: "Two-Story House Framing…",
        icon: "🏠",
    },
    SpaceRow {
        label: "Unistrut Bracket Builder",
        icon: "",
    },
    SpaceRow {
        label: "Vocal Recording Booth 3D…",
        icon: "🎙️",
    },
    SpaceRow {
        label: "Accutrol Monthly Newslett…",
        icon: "",
    },
    SpaceRow {
        label: "Domain Cutover Plan",
        icon: "",
    },
    SpaceRow {
        label: "Fix the COS Domain Now",
        icon: "",
    },
];

/// One side chat row, captures c38-c39.
#[derive(Clone, Debug)]
pub struct SideChatRow {
    pub label: &'static str,
    /// Pinned chats carry a pin icon.
    pub pinned: bool,
    /// True for the chat the user is currently in; it renders highlighted.
    pub current: bool,
    /// True when the chat has an unread blue dot.
    pub unread: bool,
}

/// Side chats in the order shown.
pub const SIDE_CHATS: &[SideChatRow] = &[
    SideChatRow {
        label: "AirForce Filter Demo",
        pinned: true,
        current: false,
        unread: false,
    },
    SideChatRow {
        label: "Git-Secure",
        pinned: true,
        current: false,
        unread: false,
    },
    SideChatRow {
        label: "Spanish practice",
        pinned: true,
        current: false,
        unread: false,
    },
    SideChatRow {
        label: "Etsy Printify Project",
        pinned: true,
        current: false,
        unread: false,
    },
    SideChatRow {
        label: "Create master plan documentation",
        pinned: false,
        current: true,
        unread: false,
    },
    SideChatRow {
        label: "Design vocal booth 3D model",
        pinned: false,
        current: false,
        unread: true,
    },
    SideChatRow {
        label: "3-D unistrut bracket builder",
        pinned: false,
        current: false,
        unread: false,
    },
    SideChatRow {
        label: "Model a two-story house",
        pinned: false,
        current: false,
        unread: false,
    },
];

/// Reactions in the long-press tray, capture c48, in order.
pub const REACTIONS: &[&str] = &["👍", "❤️", "😂", "😮", "😢", "🙏", "🔥", "🎉"];
