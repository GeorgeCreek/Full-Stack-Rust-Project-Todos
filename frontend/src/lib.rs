use yew::prelude::*;
use yew_router::prelude::*;
use wasm_bindgen::prelude::*;

mod components;
mod pages;
mod services;

use components::navbar::Navbar;
use pages::{Home, Login, Register, Todos};

#[derive(Clone, Routable, PartialEq)]
enum Route {
    #[at("/")]
    Home,
    #[at("/login")]
    Login,
    #[at("/register")]
    Register,
    #[at("/todos")]
    Todos,
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! { <Home /> },
        Route::Login => html! { <Login /> },
        Route::Register => html! { <Register /> },
        Route::Todos => html! { <Todos /> },
    }
}

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <Navbar />
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}

#[wasm_bindgen(start)]
pub fn run_app() {
    console_error_panic_hook::set_once();
    wasm_logger::init(wasm_logger::Config::default());
    log::info!("🚀 Starting Yew Todo App...");
    yew::Renderer::<App>::new().render();
    log::info!("✅ Todo App rendered successfully!");
}
