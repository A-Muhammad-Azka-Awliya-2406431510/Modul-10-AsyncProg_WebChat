#![recursion_limit = "512"]

use wasm_bindgen::prelude::*;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

mod components;
mod services;
use components::login::Login;
use components::chat::Chat;

use std::cell::RefCell;
use std::rc::Rc;

// When the `wee_alloc` feature is enabled, this uses `wee_alloc` as the global
// allocator.
//
// If you don't want to use `wee_alloc`, you can safely delete this.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[derive(Debug, Clone, Copy, PartialEq, Routable)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/chat")]
    Chat,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub type User = Rc<UserInner>;

pub const AVATAR_STYLES: [&str; 4] = [
    "adventurer-neutral",
    "bottts-neutral",
    "identicon",
    "initials",
];

pub fn avatar_url(style: &str, seed: &str) -> String {
    format!("https://api.dicebear.com/9.x/{style}/svg?seed={seed}")
}

pub fn resolve_avatar_url(style: &str, custom_url: &str, seed: &str) -> String {
    if custom_url.trim().is_empty() {
        avatar_url(style, seed)
    } else {
        custom_url.trim().to_string()
    }
}

#[derive(Debug, PartialEq)]
pub struct UserInner {
    pub username: RefCell<String>,
    pub avatar_style: RefCell<String>,
    pub avatar_custom_url: RefCell<String>,
}

fn switch(selected_route: &Route) -> Html {
    match selected_route {
        Route::Login => html! {<Login/>},
        Route::Chat => html! {<Chat/>},
        Route::NotFound => html!{<h1>{"404 baby"}</h1>},
    }
}

#[function_component(Main)]
fn main() -> Html {
    let ctx = use_state(|| {
        Rc::new(UserInner {
            username: RefCell::new("initial".into()),
            avatar_style: RefCell::new(AVATAR_STYLES[0].into()),
            avatar_custom_url: RefCell::new(String::new()),
        })
    });

    html! {
        <ContextProvider<User> context={(*ctx).clone()}>
        <BrowserRouter>
            <div class="flex w-screen h-screen">
                <Switch<Route> render={Switch::render(switch)}/>
            </div>
        </BrowserRouter>
        </ContextProvider<User>>
    }
}

#[wasm_bindgen]
pub fn run_app() -> Result<(), JsValue> {
    wasm_logger::init(wasm_logger::Config::default());
    yew::start_app::<Main>();
    Ok(())
}
