use yew::prelude::*;
use yew_router::prelude::*;
use gloo_storage::{LocalStorage, Storage};
use crate::Route;

#[function_component(Home)]
pub fn home() -> Html {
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
        <div style="max-width: 800px; margin: 0 auto; padding: 2rem; text-align: center;">
            <h1 style="font-size: 2.5rem; color: #1f2937; margin-bottom: 1rem;">
                {"Rust Todo App"}
            </h1>
            
            if is_logged_in {
                <div style="background: #dcfce7; border: 1px solid #86efac; padding: 1.5rem; border-radius: 0.5rem; margin-bottom: 2rem;">
                    <h2 style="color: #166534; margin-bottom: 1rem;">{"✓ You are logged in!"}</h2>
                    <p style="color: #15803d; margin-bottom: 1rem;">{"Authentication successful. Token stored in localStorage."}</p>
                    <div style="display: flex; gap: 1rem;">
                        <Link<Route> to={Route::Todos}>
                            <button 
                                style="background: #3b82f6; color: white; padding: 0.75rem 2rem; border: none; border-radius: 0.375rem; cursor: pointer; font-weight: 600;"
                            >
                                {"Go to Todos"}
                            </button>
                        </Link<Route>>
                        <button 
                            onclick={on_logout}
                            style="background: #dc2626; color: white; padding: 0.75rem 2rem; border: none; border-radius: 0.375rem; cursor: pointer; font-weight: 600;"
                        >
                            {"Logout"}
                        </button>
                    </div>
                </div>
            } else {
                <>
                    <p style="font-size: 1.125rem; color: #6b7280; margin-bottom: 2rem;">
                        {"A full-stack application built with Rust, Yew, and Axum"}
                    </p>
                    
                    <div style="display: flex; gap: 1rem; justify-content: center; margin-bottom: 3rem;">
                        <Link<Route> to={Route::Register}>
                            <button style="background: #3b82f6; color: white; padding: 0.75rem 2rem; border: none; border-radius: 0.375rem; cursor: pointer; font-weight: 600;">
                                {"Get Started"}
                            </button>
                        </Link<Route>>
                        <Link<Route> to={Route::Login}>
                            <button style="background: white; color: #3b82f6; padding: 0.75rem 2rem; border: 2px solid #3b82f6; border-radius: 0.375rem; cursor: pointer; font-weight: 600;">
                                {"Login"}
                            </button>
                        </Link<Route>>
                    </div>
                    
                    <div style="text-align: left; background: white; padding: 2rem; border-radius: 0.5rem; box-shadow: 0 1px 3px rgba(0,0,0,0.1);">
                        <h3 style="font-size: 1.5rem; margin-bottom: 1rem; color: #1f2937;">{"Features"}</h3>
                        <ul style="list-style: none; padding: 0;">
                            <li style="margin-bottom: 0.75rem; color: #4b5563;">
                                {"✓ JWT Authentication with secure login/register"}
                            </li>
                            <li style="margin-bottom: 0.75rem; color: #4b5563;">
                                {"✓ WebAssembly frontend with Yew"}
                            </li>
                            <li style="margin-bottom: 0.75rem; color: #4b5563;">
                                {"✓ Axum backend with PostgreSQL"}
                            </li>
                        </ul>
                    </div>
                </>
            }
        </div>
    }
}
