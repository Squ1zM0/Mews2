//! Connectors list, capture c28 (37-second screen recording, dark mode).
//! Top: Search connectors, Available and Connected tabs, Featured:
//! Google Calendar, Finances (Plaid), Messenger. Category sections
//! with See all: Productivity 27, Shopping 4, Social 8, Health 5,
//! Business 21, Your Device 7, Custom 7. Connected rows show View in
//! blue, unconnected rows show Connect in blue. Full verified list is
//! in workspace/mews2/CONNECTORS-LIST.md; the typed counts (Productivity
//! 20, Business 18) were wrong and this data replaces them.
//! The Connected tab also shows Browser and Muse Mail, which do not
//! appear as rows in the category lists.

use leptos::prelude::*;

/// One connector row. `connected` true renders "View", false "Connect".
pub struct Connector {
    pub name: &'static str,
    pub connected: bool,
}

pub struct Category {
    pub name: &'static str,
    pub connectors: &'static [Connector],
}

const fn c(name: &'static str, connected: bool) -> Connector {
    Connector { name, connected }
}

pub const FEATURED: &[Connector] = &[
    c("Google Calendar", false),
    c("Finances (Plaid)", false),
    c("Messenger", false),
];

pub const CATEGORIES: &[Category] = &[
    Category {
        name: "Productivity",
        connectors: &[
            c("Gmail", true),
            c("Google Calendar", false),
            c("Google Drive", true),
            c("Finances (Plaid)", false),
            c("Google Sheets", true),
            c("Google Docs", true),
            c("Outlook Mail", false),
            c("Google Contacts", false),
            c("Google Tasks", false),
            c("Google Slides", false),
            c("Notion", false),
            c("Outlook Calendar", false),
            c("Google Forms", false),
            c("Tailscale", false),
            c("Outlook Contacts", false),
            c("Granola", false),
            c("Philips Hue", false),
            c("Calendly", false),
            c("Todoist", false),
            c("Tessie", false),
            c("Evernote", false),
            c("1Password", false),
            c("Grubhub", false),
            c("Gumroad", false),
            c("Readwise", false),
            c("Runway", false),
            c("Uber (Courier)", false),
        ],
    },
    Category {
        name: "Shopping",
        connectors: &[
            c("Walmart", false),
            c("Gopuff", false),
            c("Instacart", false),
            c("Expedia", false),
        ],
    },
    Category {
        name: "Social",
        connectors: &[
            c("Instagram", true),
            c("Facebook", true),
            c("Messenger", false),
            c("Threads", false),
            c("Instagram Messages", true),
            c("Spotify", false),
            c("OpenTable", true),
            c("Threads Messages", false),
        ],
    },
    Category {
        name: "Health",
        connectors: &[
            c("Peloton", false),
            c("Function Health", false),
            c("HealthEx", false),
            c("Zocdoc", false),
            c("Withings", false),
        ],
    },
    Category {
        name: "Business",
        connectors: &[
            c("Meta Business Manager", false),
            c("GitHub", false),
            c("Canva", false),
            c("Dropbox", false),
            c("Zoom", false),
            c("Vercel", true),
            c("Shopify", false),
            c("Slack", false),
            c("Printify", false),
            c("Figma", false),
            c("Lovable", false),
            c("Stripe", false),
            c("QuickBooks", false),
            c("Zapier", false),
            c("HighLevel", false),
            c("Replit", false),
            c("Asana", false),
            c("Linear", false),
            c("Box", false),
            c("Klaviyo", false),
            c("vidIQ", false),
        ],
    },
    Category {
        name: "Your Device",
        connectors: &[
            c("Calendar", false),
            c("Contacts", false),
            c("Reminders", false),
            c("Health", false),
            c("Home", false),
            c("Bluetooth", false),
            c("Apple Music", false),
        ],
    },
    Category {
        name: "Custom",
        connectors: &[
            c("Github Airforcefilterdemo", true),
            c("Github Gitsecure", true),
            c("Github Pat", true),
            c("Github Price Cal", true),
            c("Github Voices By Fred", true),
            c("Motdh", true),
            c("Supabase Vpt V6", true),
        ],
    },
];

/// Names shown on the Connected tab that do not appear as category rows.
pub const CONNECTED_ONLY: &[&str] = &["Browser", "Mews2 Mail"];

/// All connected connectors, in the order they appear across categories
/// plus the Connected-only names, for the Connected tab.
pub fn connected_connectors() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for cat in CATEGORIES {
        for conn in cat.connectors {
            if conn.connected {
                out.push(conn.name);
            }
        }
    }
    out.extend_from_slice(CONNECTED_ONLY);
    out
}

fn connector_row(conn: &Connector) -> impl IntoView {
    view! {
        <div style="display:flex; align-items:center; justify-content:space-between; padding:16px 20px; border-bottom:1px solid #38383a;">
            <span style="font-size:19px; color:#ffffff;">{conn.name}</span>
            <span style="font-size:17px; font-weight:600; color:#0a84ff;">
                {if conn.connected { "View" } else { "Connect" }}
            </span>
        </div>
    }
}

#[component]
pub fn connectors_screen(
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    // No close control on this screen (c28 has no header); the prop is
    // accepted so the screen matches the settings-c interface.
    let _ = on_close;
    let (tab, set_tab) = signal(0u8); // 0 = Available, 1 = Connected
    let tab_style = move |which: u8| {
        if tab.get() == which {
            "flex:1; background:transparent; border:none; border-bottom:2px solid #0a84ff; color:#ffffff; padding:12px 0; font-size:18px; font-weight:700; cursor:pointer;"
        } else {
            "flex:1; background:transparent; border:none; border-bottom:2px solid transparent; color:#8e8e93; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
        }
    };
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="padding:16px;">
                <div style="background:#2c2c2e; border-radius:12px; padding:12px 16px; font-size:17px; color:#8e8e93; display:flex; align-items:center; gap:10px;">
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#e5e5ea" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="11" cy="11" r="8" />
                        <line x1="21" y1="21" x2="16.65" y2="16.65" />
                    </svg>
                    <span>"Search connectors"</span>
                </div>
                <div style="display:flex; margin-top:8px;">
                    <button style=move || tab_style(0) on:click=move |_| set_tab.set(0)>"Available"</button>
                    <button style=move || tab_style(1) on:click=move |_| set_tab.set(1)>"Connected"</button>
                </div>
            </div>
            {move || {
                if tab.get() == 0 {
                    view! {
                        <div>
                            <div style="padding:8px 20px 0 20px; font-size:20px; font-weight:700; color:#ffffff;">"Featured"</div>
                            <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                                {FEATURED.iter().map(connector_row).collect_view()}
                            </div>
                            {CATEGORIES
                                .iter()
                                .map(|cat| {
                                    view! {
                                        <div>
                                            <div style="display:flex; justify-content:space-between; align-items:baseline; padding:16px 20px 0 20px;">
                                                <span style="font-size:20px; font-weight:700; color:#ffffff;">{cat.name}</span>
                                                <span style="font-size:15px; color:#0a84ff;">"See all"</span>
                                            </div>
                                            <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                                                {cat.connectors.iter().map(connector_row).collect_view()}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                            {connected_connectors()
                                .into_iter()
                                .map(|name| {
                                    view! {
                                        <div style="display:flex; align-items:center; justify-content:space-between; padding:16px 20px; border-bottom:1px solid #38383a;">
                                            <span style="font-size:19px; color:#ffffff;">{name}</span>
                                            <span style="font-size:17px; font-weight:600; color:#0a84ff;">"View"</span>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
