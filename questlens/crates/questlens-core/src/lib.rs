#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Home,
    Controller,
    Settings,
}
impl Page {
    pub fn from_menu(id: &str) -> Option<Self> {
        match id {
            "home" => Some(Self::Home),
            "controller" => Some(Self::Controller),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}
#[test]
fn routes() {
    assert_eq!(Page::from_menu("controller"), Some(Page::Controller));
    assert_eq!(Page::from_menu("exit"), None);
}
