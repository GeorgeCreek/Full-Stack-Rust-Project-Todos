use yew::prelude::*;
use yew_router::prelude::*;
use web_sys::HtmlInputElement;
use wasm_bindgen_futures::spawn_local;
use gloo_storage::{LocalStorage, Storage};
use crate::services::api::{ApiClient, CreateTodo, UpdateTodo, Todo};
use crate::Route;

#[function_component(Todos)]
pub fn todos() -> Html {
    let navigator = use_navigator();
    let token = use_state(|| LocalStorage::get::<String>("auth_token").ok());
    let todos = use_state(|| Vec::<Todo>::new());
    let title = use_state(|| String::new());
    let description = use_state(|| String::new());
    let error = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let editing_id = use_state(|| None::<i64>);
    let edit_title = use_state(|| String::new());
    let edit_description = use_state(|| String::new());
    
    // New states for features
    let fetching = use_state(|| false);
    let updating_id = use_state(|| None::<i64>);
    let deleting_id = use_state(|| None::<i64>);
    let toast = use_state(|| None::<(String, String)>); // (message, type: "success"/"error")
    let search_query = use_state(|| String::new());
    let filter_status = use_state(|| String::from("all")); // "all", "active", "completed"

    // Redirect to login if no token
    {
        let navigator = navigator.clone();
        let token = (*token).clone();
        use_effect_with(token.clone(), move |token| {
            if token.is_none() {
                if let Some(nav) = navigator {
                    nav.push(&Route::Login);
                }
            }
            || ()
        });
    }

    // Fetch todos on mount
    {
        let token = (*token).clone();
        let todos = todos.clone();
        let fetching = fetching.clone();
        let toast = toast.clone();
        use_effect_with((), move |_| {
            if let Some(token) = token {
                fetching.set(true);
                spawn_local(async move {
                    match ApiClient::get_todos(&token).await {
                        Ok(fetched_todos) => {
                            todos.set(fetched_todos);
                            fetching.set(false);
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to fetch todos: {}", e).into());
                            toast.set(Some((format!("Failed to load todos: {}", e), "error".to_string())));
                            fetching.set(false);
                        }
                    }
                });
            }
            || ()
        });
    }

    // Auto-dismiss toast after 3 seconds
    {
        let toast = toast.clone();
        use_effect_with((*toast).clone(), move |current_toast| {
            if current_toast.is_some() {
                let toast = toast.clone();
                spawn_local(async move {
                    gloo_timers::future::TimeoutFuture::new(3000).await;
                    toast.set(None);
                });
            }
            || ()
        });
    }

    let title_clone = title.clone();
    let on_title_change = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        title_clone.set(input.value());
    });

    let description_clone = description.clone();
    let on_description_change = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        description_clone.set(input.value());
    });

    let onsubmit = {
        let title = title.clone();
        let description = description.clone();
        let error = error.clone();
        let loading = loading.clone();
        let token = token.clone();
        let todos = todos.clone();
        let toast = toast.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            
            let title_val = (*title).clone();
            let description_val = (*description).clone();
            let error = error.clone();
            let loading = loading.clone();
            let token_val = (*token).clone();
            let todos = todos.clone();
            let title = title.clone();
            let description = description.clone();
            let toast = toast.clone();

            if let Some(token) = token_val {
                loading.set(true);
                error.set(None);

                spawn_local(async move {
                    let request = CreateTodo {
                        title: title_val.clone(),
                        description: description_val,
                    };

                    match ApiClient::create_todo(request, &token).await {
                        Ok(new_todo) => {
                            loading.set(false);
                            title.set(String::new());
                            description.set(String::new());
                            
                            // Add new todo to list
                            let mut current_todos = (*todos).clone();
                            current_todos.push(new_todo);
                            todos.set(current_todos);
                            
                            toast.set(Some((format!("Todo '{}' created!", title_val), "success".to_string())));
                        }
                        Err(e) => {
                            loading.set(false);
                            error.set(Some(format!("Failed to create todo: {}", e)));
                            toast.set(Some((format!("Failed to create todo: {}", e), "error".to_string())));
                        }
                    }
                });
            }
        })
    };

    let on_edit = {
        let editing_id = editing_id.clone();
        let edit_title = edit_title.clone();
        let edit_description = edit_description.clone();
        Callback::from(move |todo: Todo| {
            editing_id.set(Some(todo.id));
            edit_title.set(todo.title.clone());
            edit_description.set(todo.description.unwrap_or_default());
        })
    };

    let on_cancel_edit = {
        let editing_id = editing_id.clone();
        Callback::from(move |_| {
            editing_id.set(None);
        })
    };

    let on_save_edit = {
        let editing_id = editing_id.clone();
        let edit_title = edit_title.clone();
        let edit_description = edit_description.clone();
        let token = token.clone();
        let todos = todos.clone();
        
        Callback::from(move |_| {
            if let (Some(id), Some(token)) = ((*editing_id).clone(), (*token).clone()) {
                let title = (*edit_title).clone();
                let description = (*edit_description).clone();
                let editing_id = editing_id.clone();
                let todos = todos.clone();
                
                spawn_local(async move {
                    let update = UpdateTodo {
                        title: Some(title),
                        description: Some(description),
                        completed: None,
                    };

                    match ApiClient::update_todo(id, update, &token).await {
                        Ok(updated_todo) => {
                            let mut current_todos = (*todos).clone();
                            if let Some(index) = current_todos.iter().position(|t| t.id == id) {
                                current_todos[index] = updated_todo;
                                todos.set(current_todos);
                            }
                            editing_id.set(None);
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to update: {}", e).into());
                        }
                    }
                });
            }
        })
    };

    let on_toggle = {
        let token = token.clone();
        let todos = todos.clone();
        let updating_id = updating_id.clone();
        let toast = toast.clone();
        
        Callback::from(move |todo: Todo| {
            if let Some(token) = (*token).clone() {
                let id = todo.id;
                let completed = !todo.completed;
                let todos = todos.clone();
                let updating_id = updating_id.clone();
                let toast = toast.clone();
                
                updating_id.set(Some(id));
                spawn_local(async move {
                    let update = UpdateTodo {
                        title: None,
                        description: None,
                        completed: Some(completed),
                    };

                    match ApiClient::update_todo(id, update, &token).await {
                        Ok(updated_todo) => {
                            let mut current_todos = (*todos).clone();
                            if let Some(index) = current_todos.iter().position(|t| t.id == id) {
                                current_todos[index] = updated_todo;
                                todos.set(current_todos);
                            }
                            updating_id.set(None);
                            toast.set(Some(("Todo updated!".to_string(), "success".to_string())));
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to toggle: {}", e).into());
                            updating_id.set(None);
                            toast.set(Some((format!("Failed to update: {}", e), "error".to_string())));
                        }
                    }
                });
            }
        })
    };

    let on_delete = {
        let token = token.clone();
        let todos = todos.clone();
        let deleting_id = deleting_id.clone();
        let toast = toast.clone();
        
        Callback::from(move |id: i64| {
            if let Some(token) = (*token).clone() {
                let todos = todos.clone();
                let deleting_id = deleting_id.clone();
                let toast = toast.clone();
                
                deleting_id.set(Some(id));
                spawn_local(async move {
                    match ApiClient::delete_todo(id, &token).await {
                        Ok(_) => {
                            let mut current_todos = (*todos).clone();
                            current_todos.retain(|t| t.id != id);
                            todos.set(current_todos);
                            deleting_id.set(None);
                            toast.set(Some(("Todo deleted!".to_string(), "success".to_string())));
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to delete: {}", e).into());
                            deleting_id.set(None);
                            toast.set(Some((format!("Failed to delete: {}", e), "error".to_string())));
                        }
                    }
                });
            }
        })
    };

    // Filter and search todos
    let filtered_todos: Vec<Todo> = (*todos).iter()
        .filter(|todo| {
            // Filter by status
            let status_match = match (*filter_status).as_str() {
                "active" => !todo.completed,
                "completed" => todo.completed,
                _ => true, // "all"
            };
            
            // Filter by search query
            let search_match = if (*search_query).is_empty() {
                true
            } else {
                let query_lower = (*search_query).to_lowercase();
                todo.title.to_lowercase().contains(&query_lower) ||
                todo.description.as_ref().map_or(false, |desc| desc.to_lowercase().contains(&query_lower))
            };
            
            status_match && search_match
        })
        .cloned()
        .collect();

    html! {
        <>
            <style>
                {"
                    @keyframes spin {
                        from { transform: rotate(0deg); }
                        to { transform: rotate(360deg); }
                    }
                    @keyframes slideIn {
                        from { transform: translateX(100%); opacity: 0; }
                        to { transform: translateX(0); opacity: 1; }
                    }
                "}
            </style>
            
            <div style="max-width: 800px; margin: 2rem auto; padding: 2rem;">
            <h2 style="font-size: 2rem; font-weight: bold; color: #1f2937; margin-bottom: 2rem;">{"My Todos"}</h2>
            
            // Toast Notification
            if let Some((message, toast_type)) = (*toast).clone() {
                <div style={format!("position: fixed; top: 1rem; right: 1rem; padding: 1rem 1.5rem; border-radius: 0.5rem; box-shadow: 0 4px 6px rgba(0,0,0,0.1); z-index: 1000; animation: slideIn 0.3s ease-out; {}",
                    if toast_type == "success" {
                        "background: #10b981; color: white;"
                    } else {
                        "background: #ef4444; color: white;"
                    }
                )}>
                    <div style="display: flex; align-items: center; gap: 0.5rem;">
                        <span style="font-weight: 600;">{message}</span>
                        <button 
                            onclick={{
                                let toast = toast.clone();
                                Callback::from(move |_| toast.set(None))
                            }}
                            style="background: none; border: none; color: white; cursor: pointer; font-size: 1.25rem; padding: 0; margin-left: 0.5rem;">
                            {"×"}
                        </button>
                    </div>
                </div>
            }
            
            // Create Todo Form
            <div style="background: white; padding: 2rem; border-radius: 0.5rem; box-shadow: 0 1px 3px rgba(0,0,0,0.1); margin-bottom: 2rem;">
                <h3 style="font-size: 1.25rem; font-weight: 600; color: #1f2937; margin-bottom: 1rem;">{"Create New Todo"}</h3>
                
                if let Some(err) = (*error).clone() {
                    <div style="background: #fee2e2; border: 1px solid #f87171; color: #991b1b; padding: 1rem; border-radius: 0.375rem; margin-bottom: 1rem;">
                        {err}
                    </div>
                }

                <form onsubmit={onsubmit} style="display: flex; flex-direction: column; gap: 1rem;">
                    <div>
                        <label for="todo-title" style="display: block; color: #374151; font-weight: 600; margin-bottom: 0.5rem;">
                            {"Title"}
                        </label>
                        <input 
                            id="todo-title"
                            name="todo-title"
                            type="text"
                            placeholder="Enter todo title"
                            value={(*title).clone()}
                            onchange={on_title_change}
                            required={true}
                            style="width: 100%; padding: 0.75rem; border: 1px solid #d1d5db; border-radius: 0.375rem;"
                        />
                    </div>
                    
                    <div>
                        <label for="todo-description" style="display: block; color: #374151; font-weight: 600; margin-bottom: 0.5rem;">
                            {"Description"}
                        </label>
                        <textarea 
                            id="todo-description"
                            name="todo-description"
                            placeholder="Enter todo description"
                            value={(*description).clone()}
                            onchange={on_description_change}
                            rows="3"
                            style="width: 100%; padding: 0.75rem; border: 1px solid #d1d5db; border-radius: 0.375rem; resize: vertical;"
                        />
                    </div>
                    
                    <button 
                        type="submit"
                        disabled={*loading}
                        style={format!("padding: 0.75rem 1.5rem; background: #3b82f6; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer; align-self: flex-start; display: flex; align-items: center; gap: 0.5rem; {}",
                            if *loading { "opacity: 0.7; cursor: not-allowed;" } else { "" }
                        )}
                    >
                        if *loading {
                            <>
                                <div style="width: 1rem; height: 1rem; border: 2px solid white; border-top-color: transparent; border-radius: 50%; animation: spin 0.6s linear infinite;"></div>
                                {"Creating..."}
                            </>
                        } else {
                            {"Create Todo"}
                        }
                    </button>
                </form>
            </div>

            // Todos List
            <div style="background: white; padding: 2rem; border-radius: 0.5rem; box-shadow: 0 1px 3px rgba(0,0,0,0.1);">
                <h3 style="font-size: 1.25rem; font-weight: 600; color: #1f2937; margin-bottom: 1rem;">{"Your Todos"}</h3>
                
                // Search and Filter
                <div style="display: flex; gap: 1rem; margin-bottom: 1.5rem; flex-wrap: wrap;">
                    <input 
                        type="text"
                        placeholder="🔍 Search todos..."
                        value={(*search_query).clone()}
                        oninput={{
                            let search_query = search_query.clone();
                            Callback::from(move |e: InputEvent| {
                                let input: HtmlInputElement = e.target_unchecked_into();
                                search_query.set(input.value());
                            })
                        }}
                        style="flex: 1; min-width: 200px; padding: 0.5rem 1rem; border: 1px solid #d1d5db; border-radius: 0.375rem;"
                    />
                    <div style="display: flex; gap: 0.5rem;">
                        <button
                            onclick={{
                                let filter_status = filter_status.clone();
                                Callback::from(move |_| filter_status.set("all".to_string()))
                            }}
                            style={format!("padding: 0.5rem 1rem; border-radius: 0.375rem; font-weight: 600; cursor: pointer; {}",
                                if *filter_status == "all" {
                                    "background: #3b82f6; color: white; border: none;"
                                } else {
                                    "background: white; color: #6b7280; border: 1px solid #d1d5db;"
                                }
                            )}>
                            {"All"}
                        </button>
                        <button
                            onclick={{
                                let filter_status = filter_status.clone();
                                Callback::from(move |_| filter_status.set("active".to_string()))
                            }}
                            style={format!("padding: 0.5rem 1rem; border-radius: 0.375rem; font-weight: 600; cursor: pointer; {}",
                                if *filter_status == "active" {
                                    "background: #3b82f6; color: white; border: none;"
                                } else {
                                    "background: white; color: #6b7280; border: 1px solid #d1d5db;"
                                }
                            )}>
                            {"Active"}
                        </button>
                        <button
                            onclick={{
                                let filter_status = filter_status.clone();
                                Callback::from(move |_| filter_status.set("completed".to_string()))
                            }}
                            style={format!("padding: 0.5rem 1rem; border-radius: 0.375rem; font-weight: 600; cursor: pointer; {}",
                                if *filter_status == "completed" {
                                    "background: #3b82f6; color: white; border: none;"
                                } else {
                                    "background: white; color: #6b7280; border: 1px solid #d1d5db;"
                                }
                            )}>
                            {"Completed"}
                        </button>
                    </div>
                </div>
                
                // Loading state
                if *fetching {
                    <div style="text-align: center; padding: 2rem;">
                        <div style="display: inline-block; width: 3rem; height: 3rem; border: 4px solid #e5e7eb; border-top-color: #3b82f6; border-radius: 50%; animation: spin 1s linear infinite;"></div>
                        <p style="color: #6b7280; margin-top: 1rem;">{"Loading todos..."}</p>
                    </div>
                } else if filtered_todos.is_empty() {
                    <p style="color: #6b7280; text-align: center; padding: 2rem;">
                        if (*todos).is_empty() {
                            {"No todos yet. Create your first one above!"}
                        } else {
                            {"No todos match your filters."}
                        }
                    </p>
                } else {
                    <ul style="list-style: none; padding: 0; display: flex; flex-direction: column; gap: 1rem;">
                        {for filtered_todos.iter().map(|todo| {
                            let is_editing = (*editing_id) == Some(todo.id);
                            let is_updating = (*updating_id) == Some(todo.id);
                            let is_deleting = (*deleting_id) == Some(todo.id);
                            let todo_clone = todo.clone();
                            let todo_clone2 = todo.clone();
                            let id = todo.id;
                            
                            html! {
                                <li style={format!("padding: 1.5rem; border: 2px solid {}; border-radius: 0.5rem; background: {};",
                                    if todo.completed { "#86efac" } else { "#e5e7eb" },
                                    if todo.completed { "#f0fdf4" } else { "white" }
                                )}>
                                    if is_editing {
                                        <div style="display: flex; flex-direction: column; gap: 1rem;">
                                            <input 
                                                id={format!("edit-title-{}", todo.id)}
                                                name={format!("edit-title-{}", todo.id)}
                                                type="text"
                                                value={(*edit_title).clone()}
                                                oninput={{
                                                    let edit_title = edit_title.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        let input: HtmlInputElement = e.target_unchecked_into();
                                                        edit_title.set(input.value());
                                                    })
                                                }}
                                                style="padding: 0.75rem; border: 2px solid #3b82f6; border-radius: 0.375rem; font-size: 1rem; font-weight: 600;"
                                            />
                                            <textarea 
                                                id={format!("edit-description-{}", todo.id)}
                                                name={format!("edit-description-{}", todo.id)}
                                                value={(*edit_description).clone()}
                                                oninput={{
                                                    let edit_description = edit_description.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        let input: HtmlInputElement = e.target_unchecked_into();
                                                        edit_description.set(input.value());
                                                    })
                                                }}
                                                rows="2"
                                                style="padding: 0.75rem; border: 2px solid #3b82f6; border-radius: 0.375rem; resize: vertical;"
                                            />
                                            <div style="display: flex; gap: 0.5rem;">
                                                <button 
                                                    onclick={on_save_edit.clone()}
                                                    style="padding: 0.5rem 1rem; background: #10b981; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer;"
                                                >
                                                    {"✓ Save"}
                                                </button>
                                                <button 
                                                    onclick={on_cancel_edit.clone()}
                                                    style="padding: 0.5rem 1rem; background: #6b7280; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer;"
                                                >
                                                    {"✕ Cancel"}
                                                </button>
                                            </div>
                                        </div>
                                    } else {
                                        <div style="display: flex; align-items: start; gap: 1rem;">
                                            <label for={format!("todo-completed-{}", todo.id)} style="display: flex; align-items: start; gap: 1rem; flex: 1; cursor: pointer;">
                                                if is_updating {
                                                    <div style="margin-top: 0.25rem; width: 1.25rem; height: 1.25rem; border: 2px solid #e5e7eb; border-top-color: #3b82f6; border-radius: 50%; animation: spin 0.6s linear infinite;"></div>
                                                } else {
                                                    <input 
                                                        id={format!("todo-completed-{}", todo.id)}
                                                        name={format!("todo-completed-{}", todo.id)}
                                                        type="checkbox"
                                                        checked={todo.completed}
                                                        onclick={{
                                                            let on_toggle = on_toggle.clone();
                                                            Callback::from(move |_| on_toggle.emit(todo_clone.clone()))
                                                        }}
                                                        style="margin-top: 0.25rem; width: 1.25rem; height: 1.25rem; cursor: pointer;"
                                                    />
                                                }
                                                <div style="flex: 1;">
                                                    <h4 style={format!("font-weight: 600; color: #1f2937; margin: 0 0 0.5rem 0; {}",
                                                        if todo.completed { "text-decoration: line-through; opacity: 0.6;" } else { "" }
                                                    )}>
                                                        {&todo.title}
                                                    </h4>
                                                    if let Some(desc) = &todo.description {
                                                        if !desc.is_empty() {
                                                            <p style={format!("color: #6b7280; margin: 0; {}",
                                                                if todo.completed { "text-decoration: line-through; opacity: 0.6;" } else { "" }
                                                            )}>
                                                                {desc}
                                                            </p>
                                                        }
                                                    }
                                                </div>
                                            </label>
                                            <div style="display: flex; gap: 0.5rem;">
                                                <button 
                                                    onclick={{
                                                        let on_edit = on_edit.clone();
                                                        Callback::from(move |_| on_edit.emit(todo_clone2.clone()))
                                                    }}
                                                    disabled={is_updating || is_deleting}
                                                    style={format!("padding: 0.5rem 1rem; background: #3b82f6; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer; {}",
                                                        if is_updating || is_deleting { "opacity: 0.5; cursor: not-allowed;" } else { "" }
                                                    )}
                                                >
                                                    {"✎ Edit"}
                                                </button>
                                                <button 
                                                    onclick={{
                                                        let on_delete = on_delete.clone();
                                                        Callback::from(move |_| on_delete.emit(id))
                                                    }}
                                                    disabled={is_updating || is_deleting}
                                                    style={format!("padding: 0.5rem 1rem; background: #ef4444; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 0.5rem; {}",
                                                        if is_updating || is_deleting { "opacity: 0.7;" } else { "" }
                                                    )}
                                                >
                                                    if is_deleting {
                                                        <div style="width: 1rem; height: 1rem; border: 2px solid white; border-top-color: transparent; border-radius: 50%; animation: spin 0.6s linear infinite;"></div>
                                                    } else {
                                                        {"🗑"}
                                                    }
                                                    {"Delete"}
                                                </button>
                                            </div>
                                        </div>
                                    }
                                </li>
                            }
                        })}
                    </ul>
                }
            </div>
        </div>
        </>
    }
}
