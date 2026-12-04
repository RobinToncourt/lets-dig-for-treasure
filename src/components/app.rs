use yew::prelude::*;

use crate::components::{
    JoinInfo,
    main_menu::MainMenu,
    sprite_list::SpriteList,
    utils::ignored, //
};

#[derive(Debug, Default)]
pub enum State {
    /// The entry state of the app.
    #[default]
    MainMenu,
    /// The screen to wait for others to connect.
    Lobby,
    /// The game.
    Game,
    /// The score screen.
    GameOver,
    /// Used to debug the cards' sprite.
    SpriteList,
}

#[derive(Debug)]
pub enum Message {
    Join(JoinInfo),
    Session(()),
}

#[derive(Default)]
pub struct App {
    state: State,
}
impl Component for App {
    type Message = Message;
    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        Self::default()
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        let next_state = self.on_message_received(ctx, msg);
        if let Some(state) = next_state {
            self.state = state;
            true
        } else {
            false
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        match &self.state {
            State::MainMenu => html! { <MainMenu on_join={ctx.link().callback(Message::Join)} /> },
            State::SpriteList => html! { <SpriteList /> },
            _ => todo!(),
        }
    }
}

impl App {
    fn on_message_received(&mut self, ctx: &Context<Self>, message: Message) -> Option<State> {
        match (&self.state, message) {
            (State::MainMenu, Message::Join(info)) => {
                let JoinInfo {
                    nickname,
                    lobby_name,
                    signaling_server_url,
                } = info;

                // TODO: create session.
                let session_callback = ctx.link().callback(Message::Session);

                Some(State::SpriteList)
            }
            (state, msg) => {
                ignored(state, &msg);
                None
            }
        }
    }
}
