use yew::{
    Callback,
    Html,
    component, //
};
use yew_autoprops::autoprops;

use crate::components::JoinInfo;

#[autoprops]
#[component]
pub fn Lobby(on_join: Callback<JoinInfo>) -> Html {
    todo!()
}
