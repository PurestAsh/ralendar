use gpui_kit::{
    self as gpui, AppContext, Context, Entity, Render,
    StyleRefinement, Window,
    base::{CalendarState, StyledExt, v_flex},
    component::ActiveTheme,
};

use gpui::{IntoElement, ParentElement, Styled, div};

use crate::{
    entity::{
        PagingCtrl, ScheduleModel, SelectDate, SideBarCtrl,
        ViewSwitch,
    },
    main_content::MainContent,
    side_bar::SideBar,
    title_bar::TitleBar,
};

///Root是整个渲染的根。包含侧边栏，标题栏，主内容区
/// 同时，一些无Ui的entity也在这里创建。
pub struct Root {
    sidebar: Entity<SideBar>,
    title_bar: Entity<TitleBar>,
    main_content: Entity<MainContent>,
}

impl Root {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let view_switch = cx.new(|_| ViewSwitch::new());
        let schedule = cx.new(|cx| ScheduleModel::new(cx));
        let sidebar_ctrl = cx.new(|_| SideBarCtrl::new());
        let select_date = cx.new(|_| SelectDate::new());
        let calendar_state =
            cx.new(|cx| CalendarState::new(window, cx));
        let paging_ctrl = cx.new(|_| PagingCtrl::new());
        Self {
            sidebar: cx.new(|cx| {
                SideBar::new(
                    sidebar_ctrl.clone(),
                    calendar_state,
                    schedule.clone(),
                    select_date.clone(),
                    cx,
                )
            }),
            title_bar: cx.new(|cx| {
                TitleBar::new(
                    view_switch.clone(),
                    sidebar_ctrl,
                    select_date.clone(),
                    paging_ctrl.clone(),
                    cx,
                )
            }),
            main_content: cx.new(|cx| {
                MainContent::new(
                    cx,
                    view_switch,
                    schedule,
                    select_date,
                )
            }),
        }
    }
}

impl Render for Root {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .refine_style(&StyleRefinement {
                background: Some(cx.theme().background.into()),
                ..Default::default()
            })
            .flex()
            .size_full()
            .child(self.sidebar.clone())
            .child(
                v_flex()
                    .size_full()
                    .child(self.title_bar.clone())
                    .child(self.main_content.clone()),
            )
    }
}
