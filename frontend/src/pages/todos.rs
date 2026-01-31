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
        use_effect_with((), move |_| {
            if let Some(token) = token {
                spawn_local(async move {
                    match ApiClient::get_todos(&token).await {
                        Ok(fetched_todos) => {
                            todos.set(fetched_todos);
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to fetch todos: {}", e).into());
                        }
                    }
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

            if let Some(token) = token_val {
                loading.set(true);
                error.set(None);

                spawn_local(async move {
                    let request = CreateTodo {
                        title: title_val,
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
                            
                            web_sys::console::log_1(&"Todo created successfully!".into());
                        }
                        Err(e) => {
                            loading.set(false);
                            error.set(Some(format!("Failed to create todo: {}", e)));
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
        
        Callback::from(move |todo: Todo| {
            if let Some(token) = (*token).clone() {
                let id = todo.id;
                let completed = !todo.completed;
                let todos = todos.clone();
                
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
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to toggle: {}", e).into());
                        }
                    }
                });
            }
        })
    };

    let on_delete = {
        let token = token.clone();
        let todos = todos.clone();
        
        Callback::from(move |id: i64| {
            if let Some(token) = (*token).clone() {
                let todos = todos.clone();
                
                spawn_local(async move {
                    match ApiClient::delete_todo(id, &token).await {
                        Ok(_) => {
                            let mut current_todos = (*todos).clone();
                            current_todos.retain(|t| t.id != id);
                            todos.set(current_todos);
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to delete: {}", e).into());
                        }
                    }
                });
            }
        })
    };

    html! {
        <div style="max-width: 800px; margin: 2rem auto; padding: 2rem;">
            <h2 style="font-size: 2rem; font-weight: bold; color: #1f2937; margin-bottom: 2rem;">{"My Todos"}</h2>
            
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
                        style="padding: 0.75rem 1.5rem; background: #3b82f6; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer; align-self: flex-start;"
                    >
                        if *loading {
                            {"Creating..."}
                        } else {
                            {"Create Todo"}
                        }
                    </button>
                </form>
            </div>

            // Todos List
            <div style="background: white; padding: 2rem; border-radius: 0.5rem; box-shadow: 0 1px 3px rgba(0,0,0,0.1);">
                <h3 style="font-size: 1.25rem; font-weight: 600; color: #1f2937; margin-bottom: 1rem;">{"Your Todos"}</h3>
                
                if (*todos).is_empty() {
                    <p style="color: #6b7280; text-align: center; padding: 2rem;">
                        {"No todos yet. Create your first one above!"}
                    </p>
                } else {
                    <ul style="list-style: none; padding: 0; display: flex; flex-direction: column; gap: 1rem;">
                        {for (*todos).iter().map(|todo| {
                            let is_editing = (*editing_id) == Some(todo.id);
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
                                                    style="padding: 0.5rem 1rem; background: #3b82f6; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer;"
                                                >
                                                    {"✎ Edit"}
                                                </button>
                                                <button 
                                                    onclick={{
                                                        let on_delete = on_delete.clone();
                                                        Callback::from(move |_| on_delete.emit(id))
                                                    }}
                                                    style="padding: 0.5rem 1rem; background: #ef4444; color: white; border: none; border-radius: 0.375rem; font-weight: 600; cursor: pointer;"
                                                >
                                                    {"🗑 Delete"}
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
    }
}
