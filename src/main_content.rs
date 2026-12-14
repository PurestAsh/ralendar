use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render,
    Styled, Subscription, Window, div,
};

use crate::{
    entity::{ScheduleModel, SelectDate, ViewSwitch},
    main_content::{
        day_view::DayView, month_view::MonthView, year_view::YearView,
    },
};

mod day_view;
mod month_view;
mod year_view;

/// 主要内容视图，包含年月日视图
/// 读取date_switch变量，其中，date_switch由标题栏修改。
pub struct MainContent {
    //年月日按钮控制
    view_switch: Entity<ViewSwitch>,
    //监听view_switch的改动
    _sub1: Subscription,
    //年entity
    year: Entity<YearView>,
    //月entity
    month: Entity<MonthView>,
    //日entity
    day: Entity<DayView>,
}

impl MainContent {
    pub fn new(
        cx: &mut Context<Self>,
        view_switch: Entity<ViewSwitch>,
        schedule: Entity<ScheduleModel>,
        select_date: Entity<SelectDate>,
    ) -> Self {
        let _sub1 = cx.observe(&view_switch, |_, _, cx| cx.notify());
        Self {
            view_switch: view_switch.clone(),
            _sub1,
            year: cx.new(|cx| {
                YearView::new(
                    view_switch.clone(),
                    select_date.clone(),
                    cx,
                )
            }),
            month: cx.new(|cx| {
                MonthView::new(cx, schedule, select_date.clone())
            }),
            day: cx.new(|cx| DayView::new(select_date, cx)),
        }
    }
}

impl Render for MainContent {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut content = div().size_full();
        let view_switch = self.view_switch.read(cx);

        if view_switch.is_year_view() {
            content = content.child(self.year.clone());
        } else if view_switch.is_day_view() {
            content = content.child(self.day.clone());
        } else {
            content = content.child(self.month.clone());
        }

        content
    }
}
