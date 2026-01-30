use dioxus::logger::tracing::info;
use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    LandingPage {},

    #[layout(DashboardLayout)]
        #[route("/app")]
        Dashboard {},

        #[route("/app/page-a")]
        PageA {},

        #[route("/app/page-b")]
        PageB {},
}

fn main() {
    dioxus::launch(|| rsx! { Router::<Route> {} });
}

#[component]
fn LandingPage() -> Element {
    rsx! {
        h1 { "Landing" }
        Link { to: Route::Dashboard {}, "Go to Dashboard" }
    }
}

#[component]
fn DashboardLayout() -> Element {
    use_hook(|| {
        info!("🔴 DashboardLayout MOUNTED");
    });

    rsx! {
        div {
            style: "border: 2px solid blue; padding: 20px;",
            h2 { "Dashboard Layout (should NOT re-mount)" }
            nav {
                style: "display: flex; gap: 10px; margin-bottom: 20px;",
                Link { to: Route::Dashboard {}, "Dashboard" }
                Link { to: Route::PageA {}, "Page A" }
                Link { to: Route::PageB {}, "Page B" }
                Link { to: Route::LandingPage {}, "Exit" }
            }
            Outlet::<Route> {}
        }
    }
}

#[component]
fn Dashboard() -> Element {
    use_hook(|| info!("🟢 Dashboard MOUNTED"));
    rsx! { div { h3 { "Dashboard Home" } } }
}

#[component]
fn PageA() -> Element {
    use_hook(|| info!("🟢 PageA MOUNTED"));
    rsx! { div { h3 { "Page A" } } }
}

#[component]
fn PageB() -> Element {
    use_hook(|| info!("🟢 PageB MOUNTED"));
    rsx! { div { h3 { "Page B" } } }
}
