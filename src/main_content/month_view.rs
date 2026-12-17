use std::{cell::Cell, ops::Sub, time::Instant, vec};

use chrono::{Datelike, Days, Duration, Local, NaiveDate};

use crate::{
    backend::{Backend, Cal, Event},
    dialog::new_event,
    entity::{ScheduleModel, SelectDate},
};
use gpui_kit::{
    Context, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Subscription, Window,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Theme},
    div, px, rgb,
};
use lunar_lite::{SolarDate, solar_term_on, solar_to_lunar};

pub struct MonthView {
    today: NaiveDate,
    schedule: Entity<ScheduleModel>,
    select_date: Entity<SelectDate>,
    cached: MonthCache,
    _sub: Subscription,

    #[cfg(debug_assertions)]
    c: Cell<u32>,
}

///一个月的事件缓存
struct MonthCache {
    cached_month: [CacheEntry; 42],
    y_m: (i32, u32),
    //这个是用来给日历启动的关闭用的
    dirty: bool,
}

/// 农历日
/// 事件列表。
struct CacheEntry {
    lunar_day: &'static str,
    events: Option<Vec<Event>>,
}

impl MonthCache {
    pub fn new(
        year: i32,
        month: u32,
        cache: [CacheEntry; 42],
    ) -> Self {
        Self {
            cached_month: cache,
            y_m: (year, month),
            dirty: false,
        }
    }

    pub fn is_dirty(&self, date: &NaiveDate) -> bool {
        self.dirty
            || date.year() != self.y_m.0
            || date.month() != self.y_m.1
    }

    pub fn refresh(
        &mut self,
        year: i32,
        month: u32,
        cache: [CacheEntry; 42],
    ) {
        self.cached_month = cache;
        self.y_m = (year, month);
        self.dirty = false;
    }
}

impl MonthView {
    pub fn new(
        cx: &mut Context<Self>,
        schedule: Entity<ScheduleModel>,
        select_date: Entity<SelectDate>,
    ) -> Self {
        let today = Local::now().date_naive();
        let sub1 = cx.observe(&schedule, |state, _, cx| {
            state.dirty();
            cx.notify();
        });
        let sub2 = cx.observe(&select_date, |_, _, cx| cx.notify());

        let cached_month = init_cached_month(
            &schedule,
            &(today.year(), today.month()),
            cx,
        );
        Self {
            today,
            schedule,
            select_date,
            cached: MonthCache::new(
                today.year(),
                today.month(),
                cached_month,
            ),
            _sub: Subscription::join(sub1, sub2),

            #[cfg(debug_assertions)]
            c: Cell::new(0),
        }
    }

    pub fn events_by_index(&self, index: i64) -> &Option<Vec<Event>> {
        &self.cached.cached_month[index as usize].events
    }

    pub fn lunar_day(&self, index: i64) -> &'static str {
        self.cached.cached_month[index as usize].lunar_day
    }

    pub fn try_refresh(&mut self, cx: &Context<MonthView>) {
        let date = self.select_date.read(cx).date();
        if self.cached.is_dirty(date) {
            let cached = init_cached_month(
                &self.schedule,
                &(date.year(), date.month()),
                cx,
            );
            self.cached.refresh(date.year(), date.month(), cached);
        }
    }

    pub fn dirty(&mut self) {
        self.cached.dirty = true;
    }
}

impl Render for MonthView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        let start = Instant::now();
        #[cfg(debug_assertions)]
        self.c.set(self.c.get() + 1);

        self.try_refresh(cx);

        let res = div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .child(month_view(self, cx))
            .child(detail(self, cx, window));

        #[cfg(debug_assertions)]
        {
            let end = Instant::now();
            println!(
                "第{}次月视图总渲染时间{}毫秒",
                self.c.get(),
                end.sub(start).as_millis()
            );
            self.c.set(self.c.get() + 1);
        }
        res
    }
}

/// 星期表头,参考网页一致,从周一开始。
const WEEKDAYS: [&str; 7] =
    ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const WEEKDAYS_FULL: [&str; 7] = [
    "星期日",
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
];

///一次性获取这个月的数据
fn init_cached_month(
    schedule: &Entity<ScheduleModel>,
    y_m: &(i32, u32),
    cx: &Context<MonthView>,
) -> [CacheEntry; 42] {
    #[cfg(debug_assertions)]
    let start = Instant::now();

    let start_date = month_start(y_m.0, y_m.1);
    let end_date =
        &start_date.checked_add_days(Days::new(41)).unwrap();
    let cats_id = schedule.read(cx).enabled_scheduale();

    let events = cx.global::<Backend>().day_event_filtered(
        &start_date,
        end_date,
        &cats_id,
    );

    let res = data_convertor(start_date, events);

    #[cfg(debug_assertions)]
    {
        let end = Instant::now();
        println!(
            "init_cached_month,耗时:{}毫秒,条件:{},{}",
            end.sub(start).as_millis(),
            start_date,
            end_date
        );
    }

    res
}

/// 这个月的第一天
fn month_start(year: i32, month: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let offset = first.weekday().num_days_from_monday() as i64;
    first - Duration::days(offset)
}

//把一个月视图的42单元格格式转换出来。
fn data_convertor(
    date: NaiveDate,
    events: Vec<Event>,
) -> [CacheEntry; 42] {
    let mut res: [CacheEntry; 42] = std::array::from_fn(|i| {
        let next_date =
            date.checked_add_days(Days::new(i as u64)).unwrap();
        let solar_date = SolarDate {
            year: next_date.year(),
            month: next_date.month() as u8,
            day: next_date.day() as u8,
        };

        //农历
        let lunar = solar_to_lunar(solar_date).unwrap();
        let lunar_day = if lunar.day == 1 {
            lunar.chinese_month_name()
        } else {
            lunar.chinese_day_name()
        };
        //节气
        let term = solar_term_on(solar_date).unwrap();
        let events = match term {
            None => None,
            Some(lunar_term) => Some(vec![Event::new_jieqi(
                lunar_term.chinese_name().to_string(),
                date,
            )]),
        };

        CacheEntry { lunar_day, events }
    });
    //用户事件
    for event in events {
        let i = (event.start_date - date).num_days() as usize;
        if res[i].events.is_none() {
            res[i].events = Some(vec![event]);
        } else {
            res[i].events.as_mut().unwrap().push(event);
        }
    }

    res
}

/// 各分类统一取项目主题色，不使用参考网页里的配色。
fn cal_color(theme: &Theme, cal: Cal) -> Hsla {
    match cal {
        Cal::Rest => theme.danger,
        Cal::Work => theme.secondary_foreground,
        Cal::Leave => theme.success,
        Cal::None => theme.secondary_foreground,
    }
}

fn badge(text: &'static str, color: Hsla) -> impl IntoElement {
    div()
        .h(px(16.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(color.opacity(0.18))
        .text_color(color)
        .text_xs()
        .flex()
        .items_center()
        .child(text)
}

/// 月视图单元格里的日程条（占满宽度）。
fn chip(event: &Event, theme: &Theme) -> impl IntoElement {
    let color = cal_color(theme, event.cal);
    h_flex()
        .w_full()
        .gap(px(3.))
        .px(px(4.))
        .py(px(1.))
        .rounded(px(5.))
        .bg(color.opacity(0.16))
        .child(
            div()
                .w(px(4.))
                .h(px(4.))
                .rounded_full()
                .flex_shrink_0()
                .bg(color),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_xs()
                .text_color(color)
                .child(event.title.clone()),
        )
}

fn day_cell(
    //每个月当前的日期。
    date: NaiveDate,
    select_date: &NaiveDate,
    index: i64,
    state: &mut MonthView,
    cx: &Context<MonthView>,
) -> impl IntoElement {
    let is_weekend =
        matches!(date.weekday().num_days_from_monday(), 5 | 6);
    //这一天是不是当前月。
    let is_outside = date.month() != select_date.month();
    //这一天是不是今天
    let is_today = date.eq(&state.today);
    //这一天是否被鼠标选中
    let is_selected = date.eq(select_date);

    let mut bg = if is_outside {
        cx.theme().background
    } else {
        cx.theme().muted
    };

    let mut cell = v_flex()
        .gap(px(3.))
        .p(px(6.))
        .rounded(px(10.))
        .border_1()
        .border_color(if is_outside {
            cx.theme().background
        } else {
            cx.theme().border
        })
        .on_mouse_up(
            gpui_kit::MouseButton::Left,
            cx.listener(
                move |state,
                      e: &gpui_kit::MouseUpEvent,
                      window,
                      cx| {
                    if e.click_count >= 2 {
                        new_event(window, cx);
                    }

                    state.select_date.update(
                        cx,
                        |select_date, cx| {
                            select_date.set_date(date);
                            cx.notify();
                        },
                    );
                },
            ),
        )
        .overflow_hidden();

    if is_today {
        bg = cx.theme().primary.opacity(0.14);
    }
    if is_selected {
        bg = cx.theme().primary.opacity(0.14);
        cell = cell.border_color(cx.theme().primary);
    }
    cell = cell.bg(bg);

    // 标题行：日期数字 + 角标
    let num_color = if is_today {
        cx.theme().primary_foreground
    } else if is_outside {
        cx.theme().muted_foreground
    } else if is_weekend {
        cx.theme().secondary_foreground
    } else {
        cx.theme().foreground
    };

    let mut number = div()
        .min_w(px(24.))
        .h(px(24.))
        .px(px(6.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .font_semibold()
        .text_color(num_color)
        .child(date.day().to_string());
    if is_today {
        number = number.bg(cx.theme().primary);
    }
    let day_events = state.events_by_index(index);

    let mut top = h_flex()
        .w_full()
        .items_center()
        .child(number)
        .child(div().w_full());

    // 日程条：最多三条，多余收起为 +N
    let mut chips = v_flex().w_full().gap(px(3.)).min_w(px(0.));

    //休,和班有自己的特殊颜色
    if let Some(events) = day_events {
        if events.iter().any(|event| event.cal == Cal::Rest) {
            top = top.child(badge("休", cx.theme().success));
        } else if events.iter().any(|s| s.cal == Cal::Work) {
            top = top
                .child(badge("班", cx.theme().secondary_foreground));
        }

        for event in events.iter().take(3) {
            chips = chips.child(chip(&event, cx.theme()));
        }

        if events.len() > 3 {
            chips = chips.child(
                div()
                    .pl(px(2.))
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("+{} 项", events.len() - 3)),
            );
        }
    }
    let lunar_day = state.lunar_day(index);
    top = top.child(div().child(lunar_day).text_xs().pr(px(1.)));

    cell = cell.child(top);
    cell = cell.child(chips);

    cell
}

pub fn month_view(
    state: &mut MonthView,
    cx: &Context<MonthView>,
) -> impl IntoElement {
    let mut head = div().grid().grid_cols(7).gap_1();
    for (i, wd) in WEEKDAYS.iter().enumerate() {
        let color = if i >= 5 {
            cx.theme().muted_foreground
        } else {
            cx.theme().secondary_foreground
        };
        head = head.child(
            div()
                .py(px(2.))
                .text_sm()
                .font_medium()
                .text_center()
                .text_color(color)
                .child(*wd),
        );
    }

    let mut grid = div().grid().grid_cols(7).grid_rows(6).gap_1();

    let select_date = state.select_date.read(cx).date();
    let start = month_start(select_date.year(), select_date.month());

    for n in 0..42 {
        let date = start + Duration::days(n);
        grid = grid.child(day_cell(date, select_date, n, state, cx));
    }

    v_flex()
        .size_full()
        .gap_2()
        .p_3()
        .bg(cx.theme().background)
        .child(head)
        .child(grid.flex_1().min_h(px(0.)).w_full())
}

/// 参考网页中 id="detail" 的右侧日期详情面板。
fn detail(
    state: &mut MonthView,
    cx: &Context<MonthView>,
    _: &mut Window,
) -> impl IntoElement {
    // let backend = cx.global::<Backend>();

    let theme = cx.theme();
    let select_date = state.select_date.read(cx).date();
    let is_today = state.today.eq(select_date);

    // ---------- 头部：日期、星期与假期标签 ----------
    let mut tags: Vec<gpui_kit::AnyElement> = Vec::new();
    if is_today {
        tags.push(
            div()
                .h(px(16.))
                .px(px(6.))
                .rounded(px(4.))
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
                .text_xs()
                .flex()
                .items_center()
                .child("今天")
                .into_any_element(),
        );
    }

    if tags.is_empty() {
        tags.push(
            div()
                .text_sm()
                .text_color(theme.secondary_foreground)
                .child(
                    if matches!(
                        select_date.weekday().num_days_from_monday(),
                        5 | 6
                    ) {
                        "周末休息日"
                    } else {
                        "工作日"
                    },
                )
                .into_any_element(),
        );
    }

    let head = v_flex()
        .gap_2()
        .p_4()
        .border_b_1()
        .border_color(theme.border)
        .child(
            v_flex()
                .gap_0()
                .child(
                    div()
                        .text_2xl()
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(format!(
                            "{}月{}日",
                            select_date.month(),
                            select_date.day()
                        )),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.secondary_foreground)
                        .child(format!(
                            "{}年 · {}",
                            select_date.year(),
                            WEEKDAYS_FULL[select_date
                                .weekday()
                                .num_days_from_sunday()
                                as usize],
                        )),
                ),
        )
        .child(h_flex().flex_wrap().gap_1p5().children(tags));

    let start = month_start(select_date.year(), select_date.month());

    let index = select_date.sub(start).num_days();
    let all_event = &state.events_by_index(index);
    let len = all_event.as_ref().map_or_default(|x| x.len());
    let mut body = v_flex()
        .flex_1()
        .min_h(px(0.))
        .gap_3()
        .p_4()
        .overflow_hidden()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(theme.muted_foreground)
                .child(format!("当日日程 · {} 项", len)),
        );
    if let Some(events) = all_event {
        let mut list = v_flex().gap_2().w_full();
        for event in events {
            let color = rgb(event.color);
            let mut item = h_flex()
                .w_full()
                .items_start()
                .gap_3()
                .p_3()
                .rounded(px(10.))
                .border_1()
                .border_color(theme.border)
                .child(
                    div()
                        .w(px(10.))
                        .h(px(10.))
                        .mt(px(4.))
                        .rounded(px(3.))
                        .flex_shrink_0()
                        .bg(color),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(theme.foreground)
                                .child(event.title.to_string()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(
                                    theme.secondary_foreground,
                                )
                                .child(format!(
                                    "{} · {}",
                                    "全天", event.category_name
                                )),
                        ),
                );
            if let Some(desc) = &event.description {
                item = item.child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(desc.to_string()),
                );
            }
            list = list.child(item);
        }
        body = body.child(list);
    } else {
        body = body.child(
            v_flex()
                .gap_2()
                .p_4()
                .rounded(px(10.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.4))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child("这一天还没有日程"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.secondary_foreground)
                        .child("选中月视图中的其他日期查看详情，或用下方按钮为这一天添加日程。"),
                ),
        );
    }

    v_flex()
        .h_full()
        .w(px(220.))
        .flex_shrink_0()
        .border_l_1()
        .border_color(theme.border)
        .child(head)
        .child(body)
}

#[cfg(test)]
mod test {
    use chrono::{Local, NaiveDate};

    #[test]
    fn test_add_day() {
        let now = Local::now().date_naive();
        let t = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
        let day = t - now;
        println!("day:{},hours:{}", day.num_days(), day.num_hours())
    }
}
