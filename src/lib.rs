use std::rc::Rc;
use yew::prelude::*;
use yew_router::prelude::*;

mod components;
mod services;

use components::chat::Chat;
use components::login::Login;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/chat")]
    Chat,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: &Route) -> Html {
    match routes {
        Route::Login => html! { <Login /> },
        Route::Chat => html! { <Chat /> },
        Route::NotFound => html! { <h1>{ "404" }</h1> },
    }
}

#[derive(PartialEq, Clone)]
pub struct UserInner {
    pub username: String,
}

pub type User = Rc<UserInner>;

#[function_component(Main)]
fn app() -> Html {
    let ctx = use_state(|| UserInner {
        username: "".into(),
    });

    html! {
        <ContextProvider<UseStateHandle<UserInner>> context={ctx}>
            <BrowserRouter>
                <Switch<Route> render={Switch::render(switch)} />
            </BrowserRouter>
        </ContextProvider<UseStateHandle<UserInner>>>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run_app() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::start_app::<Main>();
}