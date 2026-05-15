use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};

use crate::{
    services::{event_bus::EventBus, websocket::WebsocketService},
    avatar_url, resolve_avatar_url, User, AVATAR_STYLES,
};

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
    CycleAvatar,
    ToggleDarkMode,
    SaveAvatarUrl,
    StartEdit(usize),
    DeleteMessage(usize),
    CancelEdit,
}

#[derive(Clone, Deserialize)]
struct MessageData {
    from: String,
    message: String,
    #[serde(default)]
    timestamp: String,
    #[serde(default)]
    edited: bool,
    #[serde(default)]
    deleted: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

fn is_media_url(value: &str) -> bool {
    let normalized = value
        .trim()
        .split('?')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();

    ["png", "jpg", "jpeg", "gif", "webp", "svg", "avif"]
        .iter()
        .any(|ext| normalized.ends_with(ext))
}

fn current_time_label() -> String {
    let date = js_sys::Date::new_0();
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

fn make_message(from: String, message: String) -> MessageData {
    MessageData {
        from,
        message,
        timestamp: current_time_label(),
        edited: false,
        deleted: false,
    }
}

pub struct Chat {
    username: String,
    avatar_style: String,
    avatar_custom_url: String,
    dark_mode: bool,
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    avatar_url_input: NodeRef,
    wss: WebsocketService,
    messages: Vec<MessageData>,
    editing_message_index: Option<usize>,
    _producer: Box<dyn Bridge<EventBus>>,
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");
        let wss = WebsocketService::new();
        let username = user.username.borrow().clone();
        let avatar_style = user.avatar_style.borrow().clone();
        let avatar_custom_url = user.avatar_custom_url.borrow().clone();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(username.to_string()),
            data_array: None,
        };

        if let Ok(_) = wss
            .tx
            .clone()
            .try_send(serde_json::to_string(&message).unwrap())
        {
            log::debug!("message sent successfully");
        }

        Self {
            username,
            avatar_style,
            avatar_custom_url,
            dark_mode: false,
            users: vec![],
            messages: vec![],
            editing_message_index: None,
            chat_input: NodeRef::default(),
            avatar_url_input: NodeRef::default(),
            wss,
            _producer: EventBus::bridge(ctx.link().callback(Msg::HandleMsg)),
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                let msg: WebSocketMessage = serde_json::from_str(&s).unwrap();
                match msg.message_type {
                    MsgTypes::Users => {
                        let users_from_message = msg.data_array.unwrap_or_default();
                        self.users = users_from_message
                            .iter()
                            .map(|u| UserProfile {
                                name: u.into(),
                                avatar: format!(
                                    "https://avatars.dicebear.com/api/adventurer-neutral/{}.svg",
                                    u
                                )
                                .into(),
                            })
                            .collect();
                        return true;
                    }
                    MsgTypes::Message => {
                        let data = msg.data.unwrap_or_default();
                        let message_data = serde_json::from_str(&data)
                            .map(|mut msg: MessageData| {
                                if msg.timestamp.trim().is_empty() {
                                    msg.timestamp = current_time_label();
                                }
                                msg
                            })
                            .unwrap_or_else(|_| make_message("Unknown".into(), data));
                        self.messages.push(message_data);
                        return true;
                    }
                    _ => {
                        return false;
                    }
                }
            }
            Msg::SubmitMessage => {
                let input = self.chat_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    let text = input.value().trim().to_string();
                    if text.is_empty() {
                        return false;
                    }

                    if let Some(index) = self.editing_message_index {
                        if let Some(message) = self.messages.get_mut(index) {
                            message.message = text;
                            message.edited = true;
                            message.deleted = false;
                        }
                        self.editing_message_index = None;
                        input.set_value("");
                        return true;
                    }

                    let message = WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(text.clone()),
                        data_array: None,
                    };
                    if let Err(e) = self
                        .wss
                        .tx
                        .clone()
                        .try_send(serde_json::to_string(&message).unwrap())
                    {
                        log::debug!("error sending to channel: {:?}", e);
                    }
                    self.messages.push(make_message(self.username.clone(), text));
                    input.set_value("");
                    return true;
                }
                false
            }
            Msg::CycleAvatar => {
                if let Some((user, _)) = _ctx.link().context::<User>(Callback::noop()) {
                    let next_idx = AVATAR_STYLES
                        .iter()
                        .position(|style| *style == self.avatar_style)
                        .map(|idx| (idx + 1) % AVATAR_STYLES.len())
                        .unwrap_or(0);
                    self.avatar_style = AVATAR_STYLES[next_idx].to_string();
                    *user.avatar_style.borrow_mut() = self.avatar_style.clone();
                    return true;
                }
                false
            }
            Msg::ToggleDarkMode => {
                self.dark_mode = !self.dark_mode;
                true
            }
            Msg::SaveAvatarUrl => {
                let input = self.avatar_url_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    self.avatar_custom_url = input.value().trim().to_string();
                    if let Some((user, _)) = _ctx.link().context::<User>(Callback::noop()) {
                        *user.avatar_custom_url.borrow_mut() = self.avatar_custom_url.clone();
                    }
                    return true;
                }
                false
            }
            Msg::StartEdit(index) => {
                if let Some(message) = self.messages.get(index) {
                    if message.from != self.username || message.deleted {
                        return false;
                    }
                    if let Some(input) = self.chat_input.cast::<HtmlInputElement>() {
                        input.set_value(&message.message);
                    }
                    self.editing_message_index = Some(index);
                    return true;
                }
                false
            }
            Msg::DeleteMessage(index) => {
                if let Some(message) = self.messages.get_mut(index) {
                    if message.from != self.username {
                        return false;
                    }
                    message.message = "This message is deleted".into();
                    message.deleted = true;
                    message.edited = false;
                    if self.editing_message_index == Some(index) {
                        self.editing_message_index = None;
                        if let Some(input) = self.chat_input.cast::<HtmlInputElement>() {
                            input.set_value("");
                        }
                    }
                    return true;
                }
                false
            }
            Msg::CancelEdit => {
                self.editing_message_index = None;
                if let Some(input) = self.chat_input.cast::<HtmlInputElement>() {
                    input.set_value("");
                }
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);
        let cycle_avatar = ctx.link().callback(|_| Msg::CycleAvatar);
        let toggle_dark_mode = ctx.link().callback(|_| Msg::ToggleDarkMode);
        let save_avatar_url = ctx.link().callback(|_| Msg::SaveAvatarUrl);
        let cancel_edit = ctx.link().callback(|_| Msg::CancelEdit);
        let own_avatar = resolve_avatar_url(
            &self.avatar_style,
            &self.avatar_custom_url,
            &self.username,
        );
        let shell_class = if self.dark_mode {
            "flex w-screen bg-slate-950 text-white"
        } else {
            "flex w-screen bg-white text-slate-900"
        };
        let sidebar_class = if self.dark_mode {
            "flex-none w-64 h-screen bg-slate-900 border-r border-slate-800"
        } else {
            "flex-none w-64 h-screen bg-gray-100"
        };
        let muted_text_class = if self.dark_mode {
            "text-slate-300"
        } else {
            "text-gray-400"
        };
        let chat_body_class = if self.dark_mode {
            "w-full grow overflow-auto border-b border-slate-800 bg-slate-950"
        } else {
            "w-full grow overflow-auto border-b-2 border-gray-300"
        };
        let composer_class = if self.dark_mode {
            "w-full h-14 flex px-3 items-center bg-slate-900"
        } else {
            "w-full h-14 flex px-3 items-center"
        };
        let input_class = if self.dark_mode {
            "block w-full py-2 pl-4 mx-3 bg-slate-800 text-white placeholder-slate-400 rounded-full outline-none"
        } else {
            "block w-full py-2 pl-4 mx-3 bg-gray-100 rounded-full outline-none focus:text-gray-700"
        };
        html! {
            <div class={shell_class}>
                <div class={sidebar_class}>
                    <div class="text-xl p-3">{"Users"}</div>
                    <div class={classes!("m-3", "rounded-lg", "p-3", "border", if self.dark_mode { "border-violet-900 bg-slate-900" } else { "border-violet-100 bg-white" })}>
                        <div class="flex items-center gap-3">
                            <img class="w-12 h-12 rounded-full" src={own_avatar.clone()} alt="your avatar"/>
                            <div class="min-w-0">
                                <div class="text-sm font-semibold truncate">{self.username.clone()}</div>
                                <div class={classes!("text-xs", muted_text_class)}>{"You"}</div>
                            </div>
                        </div>
                        <button onclick={cycle_avatar} class="mt-3 w-full rounded-lg bg-violet-600 text-white text-xs font-semibold py-2">
                            {"Change Avatar"}
                        </button>
                        <input
                            ref={self.avatar_url_input.clone()}
                            value={self.avatar_custom_url.clone()}
                            class={classes!(
                                "mt-3",
                                "w-full",
                                "rounded-lg",
                                "px-3",
                                "py-2",
                                "text-sm",
                                if self.dark_mode {
                                    "bg-slate-800 text-white placeholder-slate-400"
                                } else {
                                    "bg-gray-100 text-slate-900"
                                }
                            )}
                            placeholder="Avatar URL"
                        />
                        <button onclick={save_avatar_url} class="mt-2 w-full rounded-lg border border-violet-500 text-violet-500 text-xs font-semibold py-2">
                            {"Use Image URL"}
                        </button>
                    </div>
                    {
                        self.users.clone().iter().map(|u| {
                            let avatar = if u.name == self.username {
                                own_avatar.clone()
                            } else {
                                u.avatar.clone()
                            };
                            html!{
                                <div class={classes!("flex", "m-3", "rounded-lg", "p-2", if self.dark_mode { "bg-slate-900 border border-slate-800" } else { "bg-white" })}>
                                    <div>
                                        <img class="w-12 h-12 rounded-full" src={avatar} alt="avatar"/>
                                    </div>
                                    <div class="flex-grow p-3">
                                        <div class="flex text-xs justify-between">
                                            <div>{u.name.clone()}</div>
                                        </div>
                                        <div class={classes!("text-xs", muted_text_class)}>
                                            {"Hi there!"}
                                        </div>
                                    </div>
                                </div>
                            }
                        }).collect::<Html>()
                    }
                </div>
                <div class="grow h-screen flex flex-col">
                    <div class={classes!("w-full", "h-14", "flex", "items-center", "justify-between", "px-3", if self.dark_mode { "border-b border-slate-800 bg-slate-900" } else { "border-b-2 border-gray-300" })}>
                        <div class="text-xl">{"💬 Chat!"}</div>
                        <button onclick={toggle_dark_mode} class={classes!("rounded-lg", "px-3", "py-2", "text-sm", if self.dark_mode { "bg-white text-slate-900" } else { "bg-slate-900 text-white" })}>
                            {if self.dark_mode { "Light Mode" } else { "Dark Mode" }}
                        </button>
                    </div>
                    <div class={chat_body_class}>
                        {
                            self.messages.iter().enumerate().map(|(index, m)| {
                                let avatar = if m.from == self.username {
                                    own_avatar.clone()
                                } else {
                                    self
                                        .users
                                        .iter()
                                        .find(|u| u.name == m.from)
                                        .map(|u| u.avatar.clone())
                                        .unwrap_or_else(|| avatar_url(AVATAR_STYLES[0], &m.from))
                                };
                                let start_edit = ctx.link().callback(move |_| Msg::StartEdit(index));
                                let delete_message = ctx.link().callback(move |_| Msg::DeleteMessage(index));
                                html!{
                                    <div class={classes!("flex", "items-end", "w-3/6", "m-8", "rounded-tl-lg", "rounded-tr-lg", "rounded-br-lg", if self.dark_mode { "bg-slate-900 border border-slate-800" } else { "bg-gray-100" })}>
                                        <img class="w-8 h-8 rounded-full m-3" src={avatar} alt="avatar"/>
                                        <div class="p-3 w-full">
                                            <div class="flex items-center justify-between gap-4">
                                                <div class="text-sm">
                                                    {m.from.clone()}
                                                </div>
                                                <div class={classes!("text-[11px]", if self.dark_mode { "text-slate-400" } else { "text-gray-400" })}>
                                                    {format!("{}{}", m.timestamp, if m.edited { " (edited)" } else { "" })}
                                                </div>
                                            </div>
                                            <div class={classes!("text-xs", if self.dark_mode { "text-slate-200" } else { "text-gray-500" })}>
                                                if m.deleted {
                                                    <span class="italic">{"This message is deleted"}</span>
                                                } else if is_media_url(&m.message) {
                                                    <img class="mt-3 max-h-72 rounded-lg" src={m.message.clone()} alt="shared media"/>
                                                } else {
                                                    {m.message.clone()}
                                                }
                                            </div>
                                            {
                                                if m.from == self.username {
                                                    html! {
                                                        <div class="mt-3 flex gap-2">
                                                            <button
                                                                onclick={start_edit}
                                                                disabled={m.deleted}
                                                                class={classes!("rounded-md", "px-2", "py-1", "text-[11px]", if self.dark_mode { "bg-slate-800 text-white" } else { "bg-white text-slate-700" })}
                                                            >
                                                                {"Edit"}
                                                            </button>
                                                            <button
                                                                onclick={delete_message}
                                                                class="rounded-md px-2 py-1 text-[11px] bg-red-500 text-white"
                                                            >
                                                                {"Delete"}
                                                            </button>
                                                        </div>
                                                    }
                                                } else {
                                                    Html::default()
                                                }
                                            }
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }

                    </div>
                    <div class={composer_class}>
                        <input
                            ref={self.chat_input.clone()}
                            type="text"
                            placeholder={if self.editing_message_index.is_some() { "Edit message" } else { "Message or image URL" }}
                            class={input_class}
                            name="message"
                            required=true
                        />
                        {
                            if self.editing_message_index.is_some() {
                                html! {
                                    <button onclick={cancel_edit} class={classes!("px-3", "py-2", "rounded-full", if self.dark_mode { "bg-slate-700 text-white" } else { "bg-gray-200 text-slate-700" })}>
                                        {"Cancel"}
                                    </button>
                                }
                            } else {
                                Html::default()
                            }
                        }
                        <button onclick={submit} class="p-3 shadow-sm bg-blue-600 w-10 h-10 rounded-full flex justify-center items-center color-white">
                            <svg fill="#000000" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" class="fill-white">
                                <path d="M0 0h24v24H0z" fill="none"></path><path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"></path>
                            </svg>
                        </button>
                    </div>
                </div>
            </div>
        }
    }
}
