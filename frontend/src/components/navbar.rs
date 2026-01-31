use yew::prelude::*;
use yew_router::prelude::*;
use gloo_storage::{LocalStorage, Storage};
use crate::Route;

#[function_component(Navbar)]
pub fn navbar() -> Html {
    let is_logged_in = LocalStorage::get::<String>("auth_token").is_ok();
    let navigator = use_navigator();

    let on_logout = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            let _ = LocalStorage::delete("auth_token");
            web_sys::console::log_1(&"Logged out!".into());
            if let Some(nav) = &navigator {
                nav.push(&Route::Home);
            }
        })
    };

    html! {
        <nav style="background: #1f2937; color: white; padding: 1rem 2rem;">
            <div style="max-width: 1200px; margin: 0 auto; display: flex; justify-content: space-between; align-items: center;">
                <Link<Route> to={Route::Home}>
                    <h1 style="color: white; font-size: 1.5rem; font-weight: bold; margin: 0;">
                        {"Rust Todo App"}
                    </h1>
                </Link<Route>>
                
                <div style="display: flex; gap: 1rem; align-items: center;">
                    if is_logged_in {
                        <Link<Route> to={Route::Todos}>
                            <span style="color: white; text-decoration: none;">{"Todos"}</span>
                        </Link<Route>>
                        <button 
                            onclick={on_logout}
                            style="background: #dc2626; color: white; padding: 0.5rem 1rem; border: none; border-radius: 0.375rem; cursor: pointer; font-weight: 600;"
                        >
                            {"Logout"}
                        </button>
                    } else {
                        <Link<Route> to={Route::Login}>
                            <span style="color: white; text-decoration: none;">{"Login"}</span>
                        </Link<Route>>
                        <Link<Route> to={Route::Register}>
                            <button style="background: #3b82f6; color: white; padding: 0.5rem 1rem; border: none; border-radius: 0.375rem; cursor: pointer; font-weight: 600;">
                                {"Register"}
                            </button>
                        </Link<Route>>
                    }
                </div>
            </div>
        </nav>
    }
}
