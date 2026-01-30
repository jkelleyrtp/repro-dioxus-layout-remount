use dioxus::logger::tracing::info;
use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    /// The base landing page for the site.
    #[route("/")]
    LandingPage {},

    /// Authenticate the users / orgs
    #[route("/login?:error")]
    LoginPage { error: Option<String> },

    /// The actual skyvm app - unified session view with chat + VM interface
    #[layout(DashboardLayout)]
        /// New session / chat screen
        #[route("/app")]
        DashboardNewSession {},

        /// Existing chat view
        #[route("/app/chat/:session_id?:vm_id")]
        DashboardChat {
            session_id: String,
            vm_id: Option<String>,
        },

        #[route("/app/issues")]
        DashboardIssues {},

        #[route("/app/prs")]
        DashboardPRs {},

        #[route("/app/vms")]
        DashboardVMs {},

        #[route("/app/running-vms")]
        DashboardRunningVMs {},

        #[route("/app/snapshots")]
        DashboardSnapshots {},

        #[route("/app/snapshot/:id")]
        DashboardSingleSnapshot {
            id: String,
        },

        #[route("/app/agents")]
        DashboardAgents {},

        #[route("/app/agent/:id")]
        DashboardAgentBuilder {
            id: String,
        },

        #[route("/app/ai-assistants")]
        AIAssistants {},

        #[route("/app/new-launch?:issue&:pr")]
        DashboardLaunch {
            issue: Option<String>,
            pr: Option<String>,
        },

        #[route("/app/launch?:issue&:pr&:org&:repo&:vm&:mode")]
        LaunchVM {
            issue: Option<String>,
            pr: Option<String>,
            org: Option<String>,
            repo: Option<String>,
            vm: Option<String>,
            mode: Option<String>,
        },

        #[route("/app/running/:vm_id")]
        RunningVM {
            vm_id: String,
        },

        #[route("/app/admin")]
        DashboardAdmin {},

        #[route("/app/settings")]
        DashboardSettings {},
}

const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::launch(app);

    #[cfg(feature = "server")]
    dioxus::serve(|| async move { Ok(dioxus::server::router(app)) });
}

fn app() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Router::<Route> {}
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div {
            id: "hero",
            img { src: HEADER_SVG, id: "header" }
        }
    }
}

/// Landing page
#[component]
fn LandingPage() -> Element {
    rsx! {
        Hero {}
        div {
            id: "nav",
            Link { to: Route::DashboardNewSession {}, "Go to Dashboard" }
        }
    }
}

/// Login page
#[component]
fn LoginPage(error: Option<String>) -> Element {
    rsx! {
        div {
            h1 { "Login" }
            if let Some(err) = error {
                p { style: "color: red;", "{err}" }
            }
            Link { to: Route::LandingPage {}, "Back to Home" }
        }
    }
}

/// Dashboard Layout - this is what we're testing for re-mounts
#[component]
fn DashboardLayout() -> Element {
    // This hook should only run ONCE when the layout mounts
    // If it runs again, the layout is being re-mounted
    use_hook(|| {
        info!("🔴 DashboardLayout MOUNTED - use_hook initialized!");
        info!("   If you see this message again during navigation, the layout is re-mounting!");
    });

    // Also add an effect to see renders vs mounts
    use_effect(|| {
        info!("🟡 DashboardLayout use_effect ran (this runs on every render)");
    });

    let route = use_route::<Route>();

    rsx! {
        div {
            id: "dashboard-layout",
            style: "border: 2px solid blue; padding: 20px;",

            h2 { "Dashboard Layout {route:?}" }

            nav {
                style: "margin-bottom: 20px; display: flex; flex-wrap: wrap; gap: 10px;",
                Link { to: Route::DashboardNewSession {}, "New Session" }
                Link {
                    to: Route::DashboardChat {
                        session_id: "session-1".to_string(),
                        vm_id: None,
                    },
                    "Chat 1"
                }
                Link {
                    to: Route::DashboardChat {
                        session_id: "session-2".to_string(),
                        vm_id: Some("vm-123".to_string()),
                    },
                    "Chat 2 (VM)"
                }
                Link { to: Route::DashboardIssues {}, "Issues" }
                Link { to: Route::DashboardPRs {}, "PRs" }
                Link { to: Route::DashboardVMs {}, "VMs" }
                Link { to: Route::DashboardRunningVMs {}, "Running VMs" }
                Link { to: Route::DashboardSnapshots {}, "Snapshots" }
                Link { to: Route::DashboardSingleSnapshot { id: "snap-1".to_string() }, "Snapshot 1" }
                Link { to: Route::DashboardAgents {}, "Agents" }
                Link { to: Route::DashboardAgentBuilder { id: "agent-1".to_string() }, "Agent Builder" }
                Link { to: Route::AIAssistants {}, "AI Assistants" }
                Link { to: Route::DashboardLaunch { issue: None, pr: None }, "New Launch" }
                Link { to: Route::LaunchVM { issue: None, pr: None, org: None, repo: None, vm: None, mode: None }, "Launch VM" }
                Link { to: Route::RunningVM { vm_id: "vm-abc".to_string() }, "Running VM" }
                Link { to: Route::DashboardAdmin {}, "Admin" }
                Link { to: Route::DashboardSettings {}, "Settings" }
                Link { to: Route::LandingPage {}, "Exit" }
            }

            // Child routes render here
            Outlet::<Route> {}
        }
    }
}

/// Dashboard new session page
#[component]
fn DashboardNewSession() -> Element {
    use_hook(|| {
        info!("🟢 DashboardNewSession MOUNTED");
    });

    rsx! {
        div {
            style: "background: #f0f0f0; padding: 10px;",
            h3 { "New Session" }
            p { "Start a new chat session here." }
        }
    }
}

/// Dashboard chat page
#[component]
fn DashboardChat(session_id: String, vm_id: Option<String>) -> Element {
    use_hook(|| {
        info!("🟢 DashboardChat MOUNTED with session_id: {session_id}");
    });

    rsx! {
        div {
            style: "background: #e0ffe0; padding: 10px;",
            h3 { "Chat: {session_id}" }
            if let Some(vm) = vm_id {
                p { "VM ID: {vm}" }
            }
            p { "Chat content would go here..." }
        }
    }
}

#[component]
fn DashboardIssues() -> Element {
    use_hook(|| info!("🟢 DashboardIssues MOUNTED"));
    rsx! { div { h3 { "Issues" } } }
}

#[component]
fn DashboardPRs() -> Element {
    use_hook(|| info!("🟢 DashboardPRs MOUNTED"));
    rsx! { div { h3 { "Pull Requests" } } }
}

#[component]
fn DashboardVMs() -> Element {
    use_hook(|| info!("🟢 DashboardVMs MOUNTED"));
    rsx! { div { h3 { "VMs" } } }
}

#[component]
fn DashboardRunningVMs() -> Element {
    use_hook(|| info!("🟢 DashboardRunningVMs MOUNTED"));
    rsx! { div { h3 { "Running VMs" } } }
}

#[component]
fn DashboardSnapshots() -> Element {
    use_hook(|| info!("🟢 DashboardSnapshots MOUNTED"));
    rsx! { div { h3 { "Snapshots" } } }
}

#[component]
fn DashboardSingleSnapshot(id: String) -> Element {
    use_hook(|| info!("🟢 DashboardSingleSnapshot MOUNTED: {id}"));
    rsx! { div { h3 { "Snapshot: {id}" } } }
}

#[component]
fn DashboardAgents() -> Element {
    use_hook(|| info!("🟢 DashboardAgents MOUNTED"));
    rsx! { div { h3 { "Agents" } } }
}

#[component]
fn DashboardAgentBuilder(id: String) -> Element {
    use_hook(|| info!("🟢 DashboardAgentBuilder MOUNTED: {id}"));
    rsx! { div { h3 { "Agent Builder: {id}" } } }
}

#[component]
fn AIAssistants() -> Element {
    use_hook(|| info!("🟢 AIAssistants MOUNTED"));
    rsx! { div { h3 { "AI Assistants" } } }
}

#[component]
fn DashboardLaunch(issue: Option<String>, pr: Option<String>) -> Element {
    use_hook(|| info!("🟢 DashboardLaunch MOUNTED"));
    rsx! { div { h3 { "New Launch" } } }
}

#[component]
fn LaunchVM(
    issue: Option<String>,
    pr: Option<String>,
    org: Option<String>,
    repo: Option<String>,
    vm: Option<String>,
    mode: Option<String>,
) -> Element {
    use_hook(|| info!("🟢 LaunchVM MOUNTED"));
    rsx! { div { h3 { "Launch VM" } } }
}

#[component]
fn RunningVM(vm_id: String) -> Element {
    use_hook(|| info!("🟢 RunningVM MOUNTED: {vm_id}"));
    rsx! { div { h3 { "Running VM: {vm_id}" } } }
}

#[component]
fn DashboardAdmin() -> Element {
    use_hook(|| info!("🟢 DashboardAdmin MOUNTED"));
    rsx! { div { h3 { "Admin" } } }
}

#[component]
fn DashboardSettings() -> Element {
    use_hook(|| info!("🟢 DashboardSettings MOUNTED"));
    rsx! { div { h3 { "Settings" } } }
}
