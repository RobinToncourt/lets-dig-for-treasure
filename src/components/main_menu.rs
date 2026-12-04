use yew::{
    AttrValue,
    Callback,
    Html,
    component,
    html,
    use_state, //
};
use yew_autoprops::autoprops;

use crate::{
    components::{
        JoinInfo,
        utils::text_input::TextInput, //
    },
    constants::LOBBY_NAME_REPLACER, //
};

#[autoprops]
#[component]
pub fn MainMenu(on_join: Callback<JoinInfo>) -> Html {
    let nickname = use_state(AttrValue::default);
    let lobby_name = use_state(AttrValue::default);
    let signaling_server_url = use_state(|| {
        AttrValue::Static("wss://web-socket-signaling-server.onrender.com/<lobby_name>")
    });

    let on_nickname_change = {
        let nickname = nickname.clone();
        Callback::from(move |v: AttrValue| nickname.set(v))
    };
    let on_lobby_name_change = {
        let lobby_name = lobby_name.clone();
        Callback::from(move |v: AttrValue| lobby_name.set(v))
    };
    let on_signaling_server_url_change = {
        let signaling_server_url = signaling_server_url.clone();
        Callback::from(move |v: AttrValue| signaling_server_url.set(v))
    };

    // TODO: check for lobby_name constrains
    // todo: and signaling server URL contains <lobby_name>
    let is_join_disable = nickname.is_empty()
        || lobby_name.is_empty()
        || !is_lobby_name_valid(&lobby_name)
        || !signaling_server_url.contains(LOBBY_NAME_REPLACER);

    let onclick_join = {
        let nickname = nickname.clone();
        let lobby_name = lobby_name.clone();
        let signaling_server_url = signaling_server_url.clone();
        Callback::from(move |_| {
            on_join.emit(JoinInfo {
                nickname: (*nickname).clone(),
                lobby_name: (*lobby_name).clone(),
                signaling_server_url: (*signaling_server_url).clone(),
            });
        })
    };

    html! {
        <div class="menu-box">
            <div class="fields-grid">
                <label for="nickname">{"Nickname"}</label>
                <TextInput
                    on_change={on_nickname_change}
                    value={(*nickname).clone()}
                />

                <label for="lobby">{"Lobby Name"}</label>
                <TextInput
                    on_change={on_lobby_name_change}
                    value={(*lobby_name).clone()}
                />

                <label for="signaling">{"Signaling Server URL"}</label>
                <TextInput
                    on_change={on_signaling_server_url_change}
                    value={(*signaling_server_url).clone()}
                />
            </div>

            <button
                class="join-btn"
                onclick={onclick_join}
                disabled={is_join_disable}
            >
                {"Dig In !"}
            </button>
        </div>
    }
}

fn is_lobby_name_valid(lobby_name: &str) -> bool {
    lobby_name.chars().all(char::is_alphanumeric)
}
