use yew::prelude::*;

use crate::components::{
    JoinInfo,
    main_menu::MainMenu,
    sprite_list::SpriteList,
    utils::ignored, //
};

#[derive(Debug, Default)]
pub enum State {
    #[default]
    MainMenu,
    WaitingForSignalingServer(JoinInfo),
    Lobby,
    Game,
    GameOver,
    SpriteList,
}

#[derive(Debug)]
pub enum Message {
    Join(JoinInfo),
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

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        let next = match (&self.state, msg) {
            // (State::MainMenu, Message::Join(info)) => Some(State::WaitingForSignalingServer(info)),
            (State::MainMenu, Message::Join(_info)) => Some(State::SpriteList),
            (state, msg) => {
                ignored(state, &msg);
                None
            }
        };
        if let Some(state) = next {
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
