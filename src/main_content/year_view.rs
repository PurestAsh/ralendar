use chrono::{Datelike, Duration, NaiveDate};

use gpui_kit::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription,
    base::{StyledExt, h_flex, v_flex},
    component::ActiveTheme,
    div, px,
};

use crate::entity::{SelectDate, ViewSwitch};

/// 年视图里每个月的星期表头，从周一开始。
const WEEKDAYS: [&str; 7] =
    ["一", "二", "三", "四", "五", "六", "日"];

///年视图，显示12个月的预览视图，点击这个月后，跳转到这个月视图。
/// 也就是说这个要写。DateSwitch.
pub struct YearView {
    //月份被点击时，更改为月视图
    view_switch: Entity<ViewSwitch>,
    //用来监听月视图选择的年份。同时写入选择的月份
    select_date: Entity<SelectDate>,
    _sub: Subscription,
}

impl YearView {
    pub fn new(
        view_switch: Entity<ViewSwitch>,
        select_date: Entity<SelectDate>,
        cx: &mut Context<Self>,
    ) -> Self {
        let _sub = cx.observe(&select_date, |_, _, cx| {
            cx.notify();
        });
        Self {
            view_switch,
            select_date,
            _sub,
        }
    }
}
impl Render for YearView {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let select_date = self.select_date.read(cx).date();
        let mut months =
            div().grid().grid_cols(4).grid_rows(3).gap_2();
        for month in 1..=12 {
            months = months.child(month_card(
                select_date.year(),
                month,
                cx,
            ));
        }

        v_flex()
            .size_full()
            .p_3()
            .bg(theme.background)
            .child(months.flex_1().min_h(px(0.)).w_full())
    }
}

fn day_cell(day: u32, cx: &Context<YearView>) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .h(px(20.))
        .w_full()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .rounded(px(5.))
        .hover(|this| this.bg(theme.muted))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(theme.foreground)
                .child(day.to_string()),
        )
}

fn month_card(
    year: i32,
    month: u32,
    cx: &Context<YearView>,
) -> impl IntoElement {
    let theme = cx.theme();
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .expect("invalid month");
    let offset = first.weekday().num_days_from_monday() as i64;
    let start = first - Duration::days(offset);

    let head = h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .px(px(2.))
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(theme.foreground)
                .child(format!("{}月", month)),
        )
        .child(
            div()
                .w(px(5.))
                .h(px(5.))
                .rounded_full()
                .bg(theme.primary),
        );

    let mut weekdays = div().grid().grid_cols(7).gap(px(1.));
    for (i, weekday) in WEEKDAYS.iter().enumerate() {
        weekdays = weekdays.child(
            div()
                .text_xs()
                .text_center()
                .text_color(if i >= 5 {
                    theme.muted_foreground
                } else {
                    theme.secondary_foreground
                })
                .child(*weekday),
        );
    }

    let mut grid = div().grid().grid_cols(7).gap(px(1.));
    // 固定 6 行，保证 12 个月卡片高度一致。
    for offset in 0..42 {
        let date = start + Duration::days(offset);
        if date.month() != month {
            grid = grid.child(div().h(px(20.)));
        } else {
            grid = grid.child(day_cell(date.day(), cx));
        }
    }

    v_flex()
        .h_full()
        .min_h(px(0.))
        .gap(px(3.))
        .p(px(6.))
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted.opacity(0.3))
        .overflow_hidden()
        .child(head)
        .child(weekdays)
        .child(grid)
        .on_mouse_up(
            gpui_kit::MouseButton::Left,
            cx.listener(move |state, _, _, cx| {
                //先更改月份
                state.select_date.update(cx, |select_date, cx| {
                    select_date.set_date(
                        NaiveDate::from_ymd_opt(year, month, 1)
                            .unwrap(),
                    );
                    cx.notify();
                });
                //再更改为月视图
                state.view_switch.update(cx, |view_switch, cx| {
                    view_switch.set_month();
                    cx.notify();
                })
            }),
        )
}
