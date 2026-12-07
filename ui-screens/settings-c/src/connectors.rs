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
//!
//! Fix pass 13, #7: the search is a real text input that filters the
//! list; View/Connect rows open a connector detail/connect dialog
//! (local — the actual OAuth flow is backend-gated, and the dialog
//! says so); "See all" focuses one category; the header has a back
//! arrow (to the settings-c root when `on_navigate` is passed, else
//! `on_close`) and an X wired to `on_close` (previously discarded).

use leptos::prelude::*;

fn connector_matches(conn: &Connector, q: &str) -> bool {
    q.is_empty()
        || conn.name.to_lowercase().contains(q)
}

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

/// One connector row. Tapping anywhere on the row opens the
/// connector dialog (see `connectors_screen`).
fn connector_row(
    name: &'static str,
    connected: bool,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            style="display:flex; align-items:center; justify-content:space-between; width:100%; padding:16px 20px; border:none; border-bottom:1px solid #38383a; background:transparent; cursor:pointer; text-align:left;"
            on:click=move |_| on_open.run(name)
        >
            <span style="font-size:19px; color:#ffffff;">{name}</span>
            <span style="font-size:17px; font-weight:600; color:#0a84ff;">
                {if connected { "View" } else { "Connect" }}
            </span>
        </button>
    }
}

/// The connector detail/connect dialog. Frame-level only: Connect /
/// Disconnect flip the local preview state (persisted per connector
/// name); the real OAuth flow is backend-gated and the dialog says so.
#[component]
fn ConnectorDialog(
    name: &'static str,
    connected: bool,
    on_close: Callback<()>,
    on_toggle: Callback<(&'static str, bool)>,
) -> impl IntoView {
    view! {
        <div
            style="position:fixed; inset:0; background:rgba(0,0,0,.6); display:flex; align-items:flex-end; justify-content:center; z-index:50;"
            on:click=move |_| on_close.run(())
        >
            <div
                style="width:100%; max-width:480px; background:#1c1c1e; border-radius:24px 24px 0 0; padding:20px 20px 32px;"
                role="dialog"
                aria-label=name
                on:click=move |ev| ev.stop_propagation()
            >
                <h2 style="font-size:22px; font-weight:700; margin:0 0 8px; color:#ffffff;">{name}</h2>
                <p style="font-size:16px; line-height:1.45; color:#8e8e93; margin:0;">
                    {if connected {
                        "Connected in this preview. Disconnecting here only changes the local preview."
                    } else {
                        "Connecting opens this provider's OAuth flow, which needs the backend. Connecting here only marks it connected in this preview."
                    }}
                </p>
                <div style="display:flex; gap:12px; margin-top:20px;">
                    <button
                        style="flex:1; background:#0a84ff; color:#ffffff; border:none; border-radius:999px; padding:16px 0; font-size:19px; font-weight:600; cursor:pointer;"
                        on:click=move |_| on_toggle.run((name, !connected))
                    >
                        {if connected { "Disconnect" } else { "Connect" }}
                    </button>
                    <button
                        style="flex:1; background:#2c2c2e; color:#ffffff; border:none; border-radius:999px; padding:16px 0; font-size:19px; font-weight:600; cursor:pointer;"
                        on:click=move |_| on_close.run(())
                    >
                        "Close"
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn connectors_screen(
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (tab, set_tab) = signal(0u8); // 0 = Available, 1 = Connected
    let (query, set_query) = signal(String::new());
    // Locally-connected names on top of the capture data (preview
    // state; the real connection state lives on the backend).
    let local_connected = RwSignal::new(Vec::<&'static str>::new());
    let local_disconnected = RwSignal::new(Vec::<&'static str>::new());
    let is_connected = move |name: &'static str, base: bool| -> bool {
        if local_connected.get().contains(&name) {
            true
        } else if local_disconnected.get().contains(&name) {
            false
        } else {
            base
        }
    };
    let (dialog, set_dialog) = signal(None::<&'static str>);
    let (focused, set_focused) = signal(None::<&'static str>);
    let open_connector = Callback::new(move |name: &'static str| set_dialog.set(Some(name)));
    let close_dialog = Callback::new(move |_| set_dialog.set(None));
    let toggle_connector = Callback::new(move |(name, next): (&'static str, bool)| {
        if next {
            local_connected.update(|v| {
                if !v.contains(&name) {
                    v.push(name);
                }
            });
            local_disconnected.update(|v| v.retain(|n| *n != name));
        } else {
            local_disconnected.update(|v| {
                if !v.contains(&name) {
                    v.push(name);
                }
            });
            local_connected.update(|v| v.retain(|n| *n != name));
        }
        set_dialog.set(None);
    });
    let tab_style = move |which: u8| {
        if tab.get() == which {
            "flex:1; background:transparent; border:none; border-bottom:2px solid #0a84ff; color:#ffffff; padding:12px 0; font-size:18px; font-weight:700; cursor:pointer;"
        } else {
            "flex:1; background:transparent; border:none; border-bottom:2px solid transparent; color:#8e8e93; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
        }
    };
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="display:flex; align-items:center; justify-content:space-between; padding:12px 16px 4px 16px;">
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff; cursor:pointer;"
                    aria-label="Back"
                    on:click=move |_| {
                        if let Some(cb) = on_navigate {
                            cb.run("settings-top");
                        } else {
                            close.run(());
                        }
                    }
                >
                    "‹"
                </button>
                <h1 style="margin:0; font-size:22px; font-weight:700; color:#ffffff; text-align:center;">"Connectors"</h1>
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:22px; color:#ffffff; cursor:pointer;"
                    aria-label="Close"
                    on:click=move |_| close.run(())
                >
                    "✕"
                </button>
            </div>
            <div style="padding:16px;">
                <div style="background:#2c2c2e; border-radius:12px; padding:12px 16px; font-size:17px; color:#8e8e93; display:flex; align-items:center; gap:10px;">
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#e5e5ea" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="11" cy="11" r="8" />
                        <line x1="21" y1="21" x2="16.65" y2="16.65" />
                    </svg>
                    <input
                        type="search"
                        placeholder="Search connectors"
                        aria-label="Search connectors"
                        style="border:none; outline:none; font-size:17px; flex:1; background:transparent; color:#ffffff;"
                        prop:value=move || query.get()
                        on:input=move |ev| set_query.set(event_target_value(&ev))
                    />
                </div>
                <div style="display:flex; margin-top:8px;">
                    <button style=move || tab_style(0) on:click=move |_| set_tab.set(0)>"Available"</button>
                    <button style=move || tab_style(1) on:click=move |_| set_tab.set(1)>"Connected"</button>
                </div>
            </div>
            {move || {
                let q = query.get().to_lowercase();
                if tab.get() == 0 {
                    let focus = focused.get();
                    let featured: Vec<&Connector> = FEATURED
                        .iter()
                        .filter(|conn| connector_matches(conn, &q))
                        .collect();
                    let cats: Vec<&Category> = CATEGORIES
                        .iter()
                        .filter(|cat| focus.is_none() || focus == Some(cat.name))
                        .collect();
                    let any_rows = !featured.is_empty()
                        || cats.iter().any(|cat| {
                            cat.connectors.iter().any(|conn| connector_matches(conn, &q))
                        });
                    if !any_rows {
                        return view! { <p class="mews-empty-state">"No connectors found"</p> }.into_any();
                    }
                    view! {
                        <div>
                            {move || focus.map(|name| view! {
                                <div style="padding:0 20px;">
                                    <button
                                        style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                                        on:click=move |_| set_focused.set(None)
                                    >
                                        {format!("‹ All categories (showing {name})")}
                                    </button>
                                </div>
                            })}
                            {(!featured.is_empty()).then(|| view! {
                                <div>
                                    <div style="padding:8px 20px 0 20px; font-size:20px; font-weight:700; color:#ffffff;">"Featured"</div>
                                    <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                                        {featured
                                            .into_iter()
                                            .map(|conn| {
                                                connector_row(conn.name, is_connected(conn.name, conn.connected), open_connector)
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            })}
                            {cats
                                .into_iter()
                                .map(|cat| {
                                    let rows: Vec<&Connector> = cat
                                        .connectors
                                        .iter()
                                        .filter(|conn| connector_matches(conn, &q))
                                        .collect();
                                    if rows.is_empty() {
                                        return ().into_any();
                                    }
                                    let cat_name = cat.name;
                                    view! {
                                        <div>
                                            <div style="display:flex; justify-content:space-between; align-items:baseline; padding:16px 20px 0 20px;">
                                                <span style="font-size:20px; font-weight:700; color:#ffffff;">{cat_name}</span>
                                                <button
                                                    style="background:transparent; border:none; padding:0; font-size:15px; color:#0a84ff; cursor:pointer;"
                                                    on:click=move |_| set_focused.set(Some(cat_name))
                                                >
                                                    "See all"
                                                </button>
                                            </div>
                                            <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                                                {rows
                                                    .into_iter()
                                                    .map(|conn| {
                                                        connector_row(conn.name, is_connected(conn.name, conn.connected), open_connector)
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    }.into_any()
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                } else {
                    let names: Vec<&'static str> = connected_connectors()
                        .into_iter()
                        .filter(|name| {
                            q.is_empty() || name.to_lowercase().contains(&q)
                        })
                        .filter(|name| is_connected(name, true))
                        .collect();
                    // Locally-connected names that are not in the capture's
                    // connected list yet (connected via the dialog).
                    let mut all: Vec<&'static str> = names;
                    for name in local_connected.get() {
                        if !all.contains(&name) && (q.is_empty() || name.to_lowercase().contains(&q)) {
                            all.push(name);
                        }
                    }
                    if all.is_empty() {
                        return view! { <p class="mews-empty-state">"No connectors found"</p> }.into_any();
                    }
                    view! {
                        <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
                            {all
                                .into_iter()
                                .map(|name| connector_row(name, true, open_connector))
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }
            }}
            {move || dialog.get().map(|name| {
                let base = CATEGORIES
                    .iter()
                    .flat_map(|cat| cat.connectors.iter())
                    .find(|conn| conn.name == name)
                    .map(|conn| conn.connected)
                    .unwrap_or_else(|| {
                        FEATURED.iter().find(|conn| conn.name == name).map(|conn| conn.connected).unwrap_or(false)
                    });
                let connected = is_connected(name, base);
                view! {
                    <ConnectorDialog
                        name=name
                        connected=connected
                        on_close=close_dialog
                        on_toggle=toggle_connector
                    />
                }
            })}
        </div>
    }
}
