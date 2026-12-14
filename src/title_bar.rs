use chrono::{Datelike, Days, Local, Months, NaiveDate};
use gpui_kit::base::StyledExt;
use gpui_kit::component::button::{
    Button, ButtonVariants, Toggle, ToggleGroup,
};
use gpui_kit::component::sidebar::SidebarToggleButton;
use gpui_kit::component::{ActiveTheme, IconName};
use gpui_kit::{
    Context, Entity, Render, StyleRefinement, Subscription,
    TextStyleRefinement, px,
};
use gpui_kit::{IntoElement, ParentElement, Styled, div};

use crate::dialog::new_event;
use crate::entity::{
    PagingCtrl, SelectDate, SideBarCtrl, ViewSwitch,
};

///标题栏,显示年月日. 控制年月日视图切换.控制上一页和下一页切换.
/// 因此他需要读取select_date这个共享对象,
/// 也就是说当这个对象有变化时,他需要更新自己的ui,所以要ob他
/// 同时他也能更改这个对象
///
pub struct TitleBar {
    view_switch: Entity<ViewSwitch>,

    side_bar_ctrl: Entity<SideBarCtrl>,

    select_date: Entity<SelectDate>,
    _sub1: Subscription,

    //今天,永远不变
    today: NaiveDate,

    paging: Entity<PagingCtrl>,
    _sub2: Subscription,
}

impl TitleBar {
    pub fn new(
        view_switch: Entity<ViewSwitch>,
        sidebar_ctrl: Entity<SideBarCtrl>,
        select_date: Entity<SelectDate>,
        paging: Entity<PagingCtrl>,
        cx: &mut Context<Self>,
    ) -> Self {
        let _sub1 = cx.observe(&select_date, |_, _, cx| {
            cx.notify();
        });

        let _sub2 = cx.observe(&paging, |title_bar, paging, cx| {
            let delta = paging.read(cx).delta;
            let view_switch = title_bar.view_switch.read(cx);
            if view_switch.is_day_view() {
                title_bar.select_date.update(cx, |select_date, _| {
                    select_date.date = if delta.is_positive() {
                        select_date
                            .date
                            .checked_add_days(Days::new(
                                delta.unsigned_abs(),
                            ))
                            .unwrap()
                    } else {
                        select_date
                            .date
                            .checked_sub_days(Days::new(
                                delta.unsigned_abs(),
                            ))
                            .unwrap()
                    }
                });
            } else if view_switch.is_year_view() {
                title_bar.select_date.update(cx, |select_date, _| {
                    let year = select_date.date.year() + delta as i32;
                    select_date.date =
                        NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
                });
            } else {
                title_bar.select_date.update(cx, |select_date, _| {
                    let month = select_date.date.month();
                    let year = select_date.date.year();
                    let date =
                        NaiveDate::from_ymd_opt(year, month, 1)
                            .unwrap();
                    select_date.date = if delta.is_positive() {
                        date.checked_add_months(Months::new(
                            delta as u32,
                        ))
                        .unwrap()
                    } else {
                        date.checked_sub_months(Months::new(
                            delta.unsigned_abs() as u32,
                        ))
                        .unwrap()
                    };
                });
            }
            cx.notify();
        });
        Self {
            view_switch,
            side_bar_ctrl: sidebar_ctrl,
            select_date,
            _sub1,
            today: Local::now().date_naive(),
            paging,
            _sub2,
        }
    }
}

impl Render for TitleBar {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view_switch = self.view_switch.read(cx);
        let select_date = self.select_date.read(cx).date();
        div().w_full().child(
            gpui_kit::component::TitleBar::new()
                .flex()
                .gap_1()
                .refine_style(&StyleRefinement {
                    text: TextStyleRefinement {
                        color: Some(cx.theme().foreground),
                        ..Default::default()
                    },
                    background: Some(cx.theme().background.into()),
                    ..Default::default()
                })
                .child(
                    div().relative().left(px(-6.)).child(
                        SidebarToggleButton::new()
                            //todo 侧边栏由标题栏收起.
                            .collapsed(
                                self.side_bar_ctrl
                                    .read(cx)
                                    .is_collapsed(),
                            )
                            .on_click(cx.listener(
                                |state, _, _, cx| {
                                    state.side_bar_ctrl.update(
                                        cx,
                                        |side_bar, cx| {
                                            side_bar.collapse();
                                            cx.notify();
                                        },
                                    );
                                },
                            )),
                    ),
                )
                .child(
                    div()
                        .pl_2()
                        .border_l_1()
                        .border_color(cx.theme().border)
                        .child({
                            if view_switch.is_year_view() {
                                format!("{}年", select_date.year())
                            } else if view_switch.is_day_view() {
                                format!(
                                    "{}年{}月{}日",
                                    select_date.year(),
                                    select_date.month(),
                                    select_date.day()
                                )
                            } else {
                                format!(
                                    "{}年{}月",
                                    select_date.year(),
                                    select_date.month()
                                )
                            }
                        }),
                )
                .child(div().flex_grow_1())
                .child(
                    ToggleGroup::new("date-switch")
                        .mr_2()
                        .my_1()
                        .rounded(cx.theme().radius)
                        .gap_0()
                        .border_1()
                        .border_color(cx.theme().border)
                        .child(
                            Toggle::new(0)
                                .label("年")
                                .checked(view_switch.is_year_view()),
                        )
                        .child(
                            Toggle::new(1)
                                .label("月")
                                .checked(view_switch.month_check()),
                        )
                        .child(
                            Toggle::new(2)
                                .label("日")
                                .checked(view_switch.is_day_view()),
                        )
                        .on_click(cx.listener(
                            |state, checkeds, _, cx| {
                                state.view_switch.update(
                                    cx,
                                    |view_switch, cx| {
                                        view_switch
                                            .switch_mode(checkeds);
                                        cx.notify();
                                    },
                                );
                                //todo 这里先不notify试试?看看ui会不会更新.
                                // cx.notify();
                            },
                        )),
                )
                .child(
                    Button::new("today")
                        .secondary()
                        .child("今天")
                        .mx_2()
                        .on_click(cx.listener(
                            |titlebar, _, _, cx| {
                                let today = titlebar.today;
                                titlebar.select_date.update(
                                    cx,
                                    |select_date, cx| {
                                        select_date.set_date(today);
                                        cx.notify();
                                    },
                                );
                                //todo 先试试不通知
                                // cx.notify();
                            },
                        )),
                )
                .child(
                    Button::new("left")
                        .ghost()
                        .icon(IconName::ChevronLeft)
                        .on_click(cx.listener(
                            |titlebar, _, _, cx| {
                                titlebar.paging.update(
                                    cx,
                                    |paging, cx| {
                                        paging.paging(-1);
                                        cx.notify();
                                    },
                                );
                                cx.notify();
                            },
                        )),
                )
                .child(
                    Button::new("right")
                        .ghost()
                        .icon(IconName::ChevronRight)
                        .on_click(cx.listener(
                            |titlebar, _, _, cx| {
                                titlebar.paging.update(
                                    cx,
                                    |paging, cx| {
                                        paging.paging(1);
                                        cx.notify();
                                    },
                                );
                                cx.notify();
                            },
                        )),
                )
                .child(
                    Button::new("new-event")
                        .ghost()
                        .primary()
                        .size(px(25.))
                        .on_click(|_, window, cx| {
                            new_event(window, cx);
                        })
                        .icon(IconName::Plus),
                ),
        )
    }
}
