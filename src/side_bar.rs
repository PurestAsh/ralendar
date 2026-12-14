use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription,
    base::{CalendarState, Date, h_flex},
    component::{
        Icon, IconName,
        calendar::Calendar,
        sidebar::{
            Sidebar, SidebarCollapsible, SidebarFooter, SidebarGroup,
            SidebarMenu, SidebarMenuItem,
        },
    },
    div,
    prelude::FluentBuilder,
    px, rems,
};

use crate::entity::{ScheduleModel, SelectDate, SideBarCtrl};

pub struct SideBar {
    sidebar_ctrl: Entity<SideBarCtrl>,
    _sub: Subscription,
    calendar_state: Entity<CalendarState>,
    schedule: Entity<ScheduleModel>,
    select_date: Entity<SelectDate>,
}

impl SideBar {
    pub fn new(
        sidebar_ctrl: Entity<SideBarCtrl>,
        calendar_state: Entity<CalendarState>,
        schedule: Entity<ScheduleModel>,
        select_date: Entity<SelectDate>,
        cx: &mut Context<Self>,
    ) -> Self {
        let sub1 = cx.observe(&sidebar_ctrl, |_, _, cx| {
            cx.notify();
        });
        let sub2 = cx.observe(
            &calendar_state,
            |sidebar, calendar_state, cx| {
                if let Date::Single(Some(date)) =
                    calendar_state.read(cx).date()
                {
                    sidebar.select_date.update(
                        cx,
                        |select_date, cx| {
                            select_date.date = date;
                            cx.notify();
                        },
                    );
                }
            },
        );

        Self {
            sidebar_ctrl,
            _sub: Subscription::join(sub1, sub2),
            calendar_state,
            select_date,
            schedule,
        }
    }
}

impl Render for SideBar {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        Sidebar::new(0)
            .w(px(288.))
            .h_full()
            .border_r_1()
            .collapsible(SidebarCollapsible::Offcanvas)
            .collapsed(self.sidebar_ctrl.read(cx).is_collapsed())
            .header(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(div().p_2().child("Talendar"))
                    .child(
                        // 日历的日期格是 rem 尺寸（每个 2rem），全局字号调大后
                        // 固定 248px 的默认宽度已经装不下一周了。这里按 7 个
                        // 日期格计算宽度，并在侧边栏里整体居中。
                        div().w_full().flex().justify_center().child(
                            Calendar::new(&self.calendar_state)
                                .w(rems(14.0))
                                .px(px(0.))
                                .py_2()
                                .border_0(),
                        ),
                    ),
            )
            .child(
                SidebarGroup::new("我的日历").child(
                    SidebarMenu::new().children(
                        self.schedule
                            .read(cx)
                            .all_schedule()
                            .iter()
                            .enumerate()
                            .map(|(pos, cat)| {
                                SidebarMenuItem::new(&cat.name)
                                    .icon(Icon::empty())
                                    .when(cat.enabled, |a| {
                                        a.icon(IconName::Check)
                                    })
                                    .on_click(cx.listener(
                                        move |sidebar, _, _, cx| {
                                            //这里更新要通知月视图进行率刷新啊
                                            sidebar.schedule.update(cx, |schedule,cx|{
                                                schedule.toggle_schedule(pos);
                                                //通知月视图刷新
                                                cx.notify();
                                            });
                                        },
                                    ))
                            }),
                    ),
                ),
            )
            .footer(
                SidebarFooter::new().justify_between().child(
                    h_flex()
                        .gap_2()
                        .child(IconName::CircleUser)
                        .child("Three Water"),
                ),
            )
    }
}
