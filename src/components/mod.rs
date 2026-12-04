use yew::AttrValue;

pub mod app;
mod lobby;
mod main_menu;
mod sprite_list;
mod utils;

#[derive(Debug, Clone, PartialEq)]
pub struct JoinInfo {
    pub nickname: AttrValue,
    pub lobby_name: AttrValue,
    pub signaling_server_url: AttrValue,
}
