use yew::AttrValue;

pub mod app;
pub mod main_menu;
pub mod sprite_list;
pub mod utils;

#[derive(Debug, Clone, PartialEq)]
pub struct JoinInfo {
    pub nickname: AttrValue,
    pub lobby_name: AttrValue,
    pub signaling_server_url: AttrValue,
}
