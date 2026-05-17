use crate::Route;
use crate::UserInner;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<UseStateHandle<UserInner>>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| {
            user.set(UserInner {
                username: (*username).clone(),
            })
        })
    };

    html! {
        <div class="login">
            <input type="text" placeholder="Username" {oninput} />
            <Link<Route> to={Route::Chat}>
                <button {onclick} disabled={username.len() < 2}>{"Connect"}</button>
            </Link<Route>>
        </div>
    }
}