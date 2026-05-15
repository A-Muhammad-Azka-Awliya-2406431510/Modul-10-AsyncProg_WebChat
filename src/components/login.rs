use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::{resolve_avatar_url, Route, User, AVATAR_STYLES, avatar_url};

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");
    let selected_avatar = use_state(|| user.avatar_style.borrow().clone());
    let custom_avatar_url = use_state(|| user.avatar_custom_url.borrow().clone());
    
    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        let selected_avatar = selected_avatar.clone();
        let custom_avatar_url = custom_avatar_url.clone();
        Callback::from(move |_| {
            *user.username.borrow_mut() = (*username).clone();
            *user.avatar_style.borrow_mut() = (*selected_avatar).clone();
            *user.avatar_custom_url.borrow_mut() = (*custom_avatar_url).clone();
        })
    };

    let on_avatar_url_input = {
        let custom_avatar_url = custom_avatar_url.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            custom_avatar_url.set(input.value());
        })
    };

    let preview_name = if username.is_empty() {
        "Guest"
    } else {
        username.as_str()
    };

    html! {
        <div class="bg-gray-800 flex w-screen min-h-screen">
            <div class="container mx-auto flex justify-center items-center p-6">
                <div class="w-full max-w-3xl bg-white rounded-2xl shadow-2xl p-8">
                    <div class="flex flex-col md:flex-row gap-8 items-center">
                        <div class="flex flex-col items-center w-full md:w-72">
                            <img
                                class="w-36 h-36 rounded-full border-4 border-violet-200 bg-gray-50"
                                src={resolve_avatar_url(selected_avatar.as_str(), custom_avatar_url.as_str(), preview_name)}
                                alt="avatar preview"
                            />
                            <div class="mt-4 text-lg font-semibold text-gray-700">
                                {preview_name}
                            </div>
                            <div class="text-sm text-gray-400">
                                {"Avatar preview"}
                            </div>
                        </div>
                        <div class="flex-1 w-full">
                            <form class="space-y-6">
                                <div>
                                    <label class="block text-sm font-medium text-gray-600 mb-2">
                                        {"Username"}
                                    </label>
                                    <input {oninput} class="w-full rounded-xl p-4 border text-gray-800 border-gray-200 bg-white" placeholder="Username"/>
                                </div>
                                <div>
                                    <div class="block text-sm font-medium text-gray-600 mb-2">
                                        {"Choose avatar"}
                                    </div>
                                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                        {
                                            AVATAR_STYLES.iter().map(|style| {
                                                let style_name = (*style).to_string();
                                                let selected_avatar = selected_avatar.clone();
                                                let is_selected = selected_avatar.as_str() == *style;
                                                let onclick = Callback::from(move |_| {
                                                    selected_avatar.set(style_name.clone());
                                                });
                                                html! {
                                                    <button
                                                        type="button"
                                                        {onclick}
                                                        class={classes!(
                                                            "rounded-2xl",
                                                            "border",
                                                            "p-3",
                                                            "flex",
                                                            "flex-col",
                                                            "items-center",
                                                            "gap-2",
                                                            "transition",
                                                            if is_selected {
                                                                "border-violet-500 ring-2 ring-violet-200 bg-violet-50"
                                                            } else {
                                                                "border-gray-200 hover:border-violet-300"
                                                            }
                                                        )}
                                                    >
                                                        <img
                                                            class="w-16 h-16 rounded-full bg-gray-50"
                                                            src={avatar_url(style, preview_name)}
                                                            alt="avatar option"
                                                        />
                                                        <span class="text-xs text-gray-600 text-center">
                                                            {style.replace("-neutral", "").replace('-', " ")}
                                                        </span>
                                                    </button>
                                                }
                                            }).collect::<Html>()
                                        }
                                    </div>
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-gray-600 mb-2">
                                        {"Custom avatar URL"}
                                    </label>
                                    <input
                                        value={(*custom_avatar_url).clone()}
                                        oninput={on_avatar_url_input}
                                        class="w-full rounded-xl p-4 border text-gray-800 border-gray-200 bg-white"
                                        placeholder="https://example.com/avatar.png"
                                    />
                                    <div class="mt-2 text-xs text-gray-400">
                                        {"Leave blank to use a generated avatar style."}
                                    </div>
                                </div>
                                <Link<Route> to={Route::Chat}>
                                    <button {onclick} disabled={username.len()<1} class="w-full px-8 rounded-xl bg-violet-600 text-white font-bold p-4 uppercase border-violet-600 border">
                                        {"Go Chatting!"}
                                    </button>
                                </Link<Route>>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
