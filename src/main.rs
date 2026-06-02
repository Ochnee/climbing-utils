use yew::prelude::*;
use yew_router::prelude::*;

mod chaos_wall;
use chaos_wall::ChaosWall;

mod climbing_logger;
use climbing_logger::log_types::LogTypes;

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[at("/")]
    Home,
    #[at("/chaos-wall")]
    ChaosWall,
    #[at("/log-types")]
    LogTypes,
    #[not_found]
    #[at("/404")]
    NotFound,
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch_route} />
        </BrowserRouter>
    }
}

fn switch_route(route: Route) -> Html {
    match route {
        Route::Home => html! { <Redirect<Route> to={Route::ChaosWall} /> },
        Route::ChaosWall => html! {
            <Layout>
                <ChaosWall />
            </Layout>
        },
        Route::LogTypes => html! {
            <Layout>
                <LogTypes />
            </Layout>
        },
        Route::NotFound => html! {
            <Layout>
                <div style="padding: 20px;">
                    <h1>{ "404 - Not Found" }</h1>
                </div>
            </Layout>
        },
    }
}

#[derive(Properties, PartialEq)]
struct LayoutProps {
    children: Html,
}

#[function_component]
fn Layout(props: &LayoutProps) -> Html {
    let menu_open = use_state(|| false);
    let climbing_logger_open = use_state(|| true);
    let toggle_menu = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| menu_open.set(!*menu_open))
    };
    let close_menu = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| menu_open.set(false))
    };
    let toggle_climbing_logger = {
        let climbing_logger_open = climbing_logger_open.clone();
        Callback::from(move |_| climbing_logger_open.set(!*climbing_logger_open))
    };
    let navigator = use_navigator().unwrap();
    let on_chaos_wall = {
        let navigator = navigator.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            menu_open.set(false);
            navigator.push(&Route::ChaosWall);
        })
    };
    let on_log_types = {
        let navigator = navigator.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            menu_open.set(false);
            navigator.push(&Route::LogTypes);
        })
    };

    let sidebar_style = if *menu_open {
        "transform: translateX(0);"
    } else {
        "transform: translateX(-100%);"
    };

    html! {
        <>
            <style>{"
                * { margin: 0; padding: 0; box-sizing: border-box; }
                body { background: #111; }
                .app-shell { display: flex; min-height: 100vh; background: #292929; color: #eee; font-family: sans-serif; }
                .sidebar { position: fixed; top: 0; left: 0; bottom: 0; width: 240px; background: #1a1a1a; z-index: 99; padding: 20px; transition: transform 0.3s; overflow-y: auto; }
                .overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.5); z-index: 98; }
                .hamburger { display: block; padding: 12px; cursor: pointer; font-size: 1.5rem; color: #fff; background: #1a1a1a; }
                .content-wrap { flex: 1; display: flex; flex-direction: column; min-height: 100vh; }
                .content-wrap main { display: flex; flex-direction: column; }
                .nav-link { display: block; padding: 10px 12px; color: #aaa; text-decoration: none; border-radius: 6px; font-size: 0.95rem; }
                .nav-link:hover { background: #333; color: #fff; }
                .nav-link.active { background: #333; color: #fff; font-weight: bold; }
                .sidebar-title { font-size: 1.2rem; font-weight: bold; margin-bottom: 24px; color: #fff; padding: 0 12px; }
                .nav-section { display: flex; align-items: center; justify-content: space-between; padding: 10px 12px; color: #ccc; border-radius: 6px; font-size: 0.95rem; cursor: pointer; }
                .nav-section:hover { background: #333; }
                .nav-arrow { font-size: 0.8rem; color: #888; }
                .nav-sublink { display: block; padding: 8px 12px 8px 28px; color: #888; text-decoration: none; border-radius: 6px; font-size: 0.88rem; cursor: pointer; }
                .nav-sublink:hover { background: #333; color: #fff; }
                .chaos-wall { flex: 1; display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center; gap: 32px; padding: 20px; }
                .chaos-wall h1 { font-size: 1.5rem; color: #fff; }
                .generate-btn { padding: 16px 48px; font-size: 1.2rem; border: none; border-radius: 10px; background: #2a6ef5; color: #fff; cursor: pointer; -webkit-tap-highlight-color: transparent; }
                .generate-btn:hover { background: #1a5ed5; }
                .generate-btn:active { background: #0d4ab5; }
                .chaos-wall .result { display: flex; gap: 48px; font-size: 2.2rem; font-weight: bold; color: #eee; }
                @media (max-width: 900px) {
                    .chaos-wall .result { font-size: 1.6rem; gap: 16px; flex-direction: column; }
                    .chaos-wall h1 { font-size: 1.2rem; }
                    .generate-btn { padding: 20px 0; width: 100%; max-width: 320px; font-size: 1.3rem; }
                }
                @media (min-width: 901px) {
                    .sidebar { position: static !important; transform: none !important; height: 100vh; }
                    .overlay { display: none !important; }
                    .hamburger { display: none !important; }
                    .content-wrap { margin-left: 0; }
                }
            "}</style>

            if *menu_open {
                <div class="overlay" onclick={close_menu.clone()} />

            }

            <div class="app-shell">
                <nav class="sidebar" style={sidebar_style}>
                    <div class="sidebar-title">{ "Climbing Utils" }</div>
                    <div style="display: flex; flex-direction: column; gap: 2px;">
                        <div class="nav-section" onclick={toggle_climbing_logger.clone()}>
                            <span>{ "Climbing Logger" }</span>
                            <span class="nav-arrow">{ if *climbing_logger_open { "▾" } else { "▸" } }</span>
                        </div>
                        if *climbing_logger_open {
                            <div class="nav-sublink" onclick={on_log_types.clone()}>
                                { "Log Types" }
                            </div>
                        }
                        <div class="nav-link" onclick={on_chaos_wall.clone()}>
                            { "Chaos Wall Generator" }
                        </div>
                    </div>
                </nav>

                <div class="content-wrap">
                    <div class="hamburger" onclick={toggle_menu}>
                        { "☰" }
                    </div>
                    <main style="padding: 20px; flex: 1;">
                        { props.children.clone() }
                    </main>
                </div>
            </div>
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
