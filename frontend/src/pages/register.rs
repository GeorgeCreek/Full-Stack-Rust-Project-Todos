use yew::prelude::*;
use yew_router::prelude::*;
use web_sys::HtmlInputElement;
use wasm_bindgen_futures::spawn_local;
use crate::services::api::{ApiClient, RegisterRequest};
use crate::Route;

#[function_component(Register)]
pub fn register() -> Html {
    let username = use_state(|| String::new());
    let email = use_state(|| String::new());
    let password = use_state(|| String::new());
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let navigator = use_navigator();

    let username_clone = username.clone();
    let on_username_change = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        username_clone.set(input.value());
    });

    let email_clone = email.clone();
    let on_email_change = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        email_clone.set(input.value());
    });

    let password_clone = password.clone();
    let on_password_change = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        password_clone.set(input.value());
    });

    let onsubmit = {
        let username = username.clone();
        let email = email.clone();
        let password = password.clone();
        let error = error.clone();
        let loading = loading.clone();
        let navigator = navigator.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            
            let username = (*username).clone();
            let email = (*email).clone();
            let password = (*password).clone();
            let error = error.clone();
            let loading = loading.clone();
            let navigator = navigator.clone();

            loading.set(true);
            error.set(None);

            spawn_local(async move {
                let request = RegisterRequest {
                    username,
                    email,
                    password,
                };

                match ApiClient::register(request).await {
                    Ok(_user) => {
                        loading.set(false);
                        web_sys::console::log_1(&"Registration successful!".into());
                        if let Some(nav) = navigator {
                            nav.push(&Route::Login);
                        }
                    }
                    Err(e) => {
                        loading.set(false);
                        error.set(Some(format!("Registration failed: {}", e)));
                    }
                }
            });
        })
    };

    html! {
        <div style="max-width: 500px; margin: 2rem auto; padding: 2rem;">
            <div style="background: white; padding: 2rem; border-radius: 0.5rem; box-shadow: 0 1px 3px rgba(0,0,0,0.1);">
                <h2 style="font-size: 1.5rem; font-weight: bold; color: #1f2937; margin-bottom: 1.5rem;">{"Register"}</h2>
                
                if let Some(err) = (*error).clone() {
                    <div style="background: #fee2e2; border: 1px solid #f87171; color: #991b1b; padding: 1rem; border-radius: 0.375rem; margin-bottom: 1rem;">
                        {err}
                    </div>
                }

                <form onsubmit={onsubmit} style="display: flex; flex-direction: column; gap: 1rem;">
                    <div>
                        <label style="display: block; color: #374151; font-weight: 600; margin-bottom: 0.5rem;">
                            {"Username"}
                        </label>
                        <input 
                            type="text"
                            placeholder="Choose a username"
                            value={(*username).clone()}
                            onchange={on_username_change}
                            required={true}
                            style="width: 100%; padding: 0.75rem; border: 1px solid #d1d5db; border-radius: 0.375rem;"
                        />
                    </div>
                    
                    <div>
                        <label style="display: block; color: #374151; font-weight: 600; margin-bottom: 0.5rem;">
                            {"Email"}
                        </label>
                        <input 
                            type="email"
                            placeholder="Enter your email"
                            value={(*email).clone()}
                            onchange={on_email_change}
                            required={true}
                            style="width: 100%; padding: 0.75rem; border: 1px solid #d1d5db; border-radius: 0.375rem;"
                        />
                    </div>
                    
                    <div>
                        <label style="display: block; color: #374151; font-weight: 600; margin-bottom: 0.5rem;">
                            {"Password"}
                        </label>
                        <input 
                            type="password"
                            placeholder="Choose a password"
                            value={(*password).clone()}
                            onchange={on_password_change}
                            required={true}
                            minlength="6"
                            style="width: 100%; padding: 0.75rem; border: 1px solid #d1d5db; border-radius: 0.375rem;"
                        />
                    </div>
                    
                    <button 
                        type="submit"
                        disabled={*loading}
                        style="width: 100%; padding: 0.75rem; background: #3b82f6; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer;"
                    >
                        if *loading {
                            {"Registering..."}
                        } else {
                            {"Register"}
                        }
                    </button>
                </form>
                
                <p style="margin-top: 1rem; text-align: center; color: #6b7280;">
                    {"Already have an account? "}
                    <Link<Route> to={Route::Login}>
                        <span style="color: #3b82f6; cursor: pointer;">{"Login here"}</span>
                    </Link<Route>>
                </p>
            </div>
        </div>
    }
}
