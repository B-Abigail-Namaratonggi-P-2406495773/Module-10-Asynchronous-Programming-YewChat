use crate::services::event_bus::EventBus;
use crate::services::websocket::WebsocketService;
use crate::UserInner;
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
    UpdateInput(String),
}

#[derive(Deserialize)]
struct MessageData {
    from: String,
    message: String,
    time: Option<u64>,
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

pub struct Chat {
    users: Vec<String>,
    chat_input: String,
    wss: WebsocketService,
    messages: Vec<MessageData>,
    _producer: Box<dyn Bridge<EventBus>>,
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<UseStateHandle<UserInner>>(Callback::noop())
            .expect("context to be set");

        let mut wss = WebsocketService::new();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(user.username.clone()),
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
            users: vec![],
            messages: vec![],
            chat_input: String::new(),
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
                        self.users = msg.data_array.unwrap_or_default();
                        true
                    }
                    MsgTypes::Message => {
                        let message_data: MessageData =
                            serde_json::from_str(&msg.data.unwrap()).unwrap();
                        self.messages.push(message_data);
                        true
                    }
                    _ => false,
                }
            }
            Msg::SubmitMessage => {
                let message = WebSocketMessage {
                    message_type: MsgTypes::Message,
                    data: Some(self.chat_input.clone()),
                    data_array: None,
                };

                if let Ok(_) = self
                    .wss
                    .tx
                    .clone()
                    .try_send(serde_json::to_string(&message).unwrap())
                {
                    log::debug!("message sent successfully");
                }
                self.chat_input = String::new();
                true
            }
            Msg::UpdateInput(s) => {
                self.chat_input = s;
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);

        html! {
            <div class="chat-container">
                <div class="users">
                    {
                        self.users.iter().map(|user| {
                            html! {
                                <div class="user">
                                    { user }
                                </div>
                            }
                        }).collect::<Html>()
                    }
                </div>
                <div class="chat-box">
                    <div class="messages">
                        {
                            self.messages.iter().map(|msg| {
                                html! {
                                    <div class="message">
                                        <strong>{ format!("{}: ", msg.from) }</strong>
                                        { &msg.message }
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>
                    <div class="input-area">
                        <input type="text"
                            value={self.chat_input.clone()}
                            oninput={ctx.link().callback(|e: InputEvent| {
                                let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                                Msg::UpdateInput(input.value())
                            })}
                        />
                        <button onclick={submit}>{"Send"}</button>
                    </div>
                </div>
            </div>
        }
    }
}