use chrono::{Local, NaiveDate};
use gpui_kit::Context;

use crate::backend::{Backend, Category};

/// 共享日程的启用和关闭状态
/// 目前就侧边栏改，然后月视图监听。
pub struct ScheduleModel {
    //所有日程
    cats: Vec<Category>,
}

impl ScheduleModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            cats: cx.global::<Backend>().get_categories(),
        }
    }

    ///当前已经启用的日历id
    pub fn enabled_scheduale(&self) -> Vec<i64> {
        self.cats
            .iter()
            .filter(|cat| cat.enabled)
            .map(|cat| cat.id)
            .collect()
    }

    ///所有日历
    pub fn all_schedule(&self) -> &Vec<Category> {
        &self.cats
    }

    pub fn toggle_schedule(&mut self, pos: usize) {
        self.cats.get_mut(pos).map(|cat| {
            cat.enabled = !cat.enabled;
            cat
        });
    }
}

///年月日视图切换数据
pub struct ViewSwitch {
    //年月日按钮控制
    date_switch: [bool; 3],
}

impl ViewSwitch {
    pub fn new() -> Self {
        Self {
            date_switch: [false, true, false],
        }
    }

    pub fn is_year_view(&self) -> bool {
        self.date_switch[0]
    }

    pub fn month_check(&self) -> bool {
        self.date_switch[1]
    }

    pub fn is_day_view(&self) -> bool {
        self.date_switch[2]
    }

    // 设为月视图
    pub fn set_month(&mut self) {
        self.date_switch[0] = false;
        self.date_switch[1] = true;
        self.date_switch[2] = false;
    }

    pub fn switch_mode(&mut self, checkeds: &Vec<bool>) {
        for i in 0..3 {
            self.date_switch[i] ^= checkeds[i];
        }
    }
}

///月视图下选择的日期。当从月视图的2026年切换到年视图时，也要显示2026年。
///当从年视图选择2019-10时，月视图也要读取这个值。
///也就是说月视图ob他，同时写入他。年视图写入他，同时也ob他
/// 问题：月视图写入时，年视图会不会刷新？
/// 范围 main_content范围内
/// 日视图也会读取这个状态
pub struct SelectDate {
    pub date: NaiveDate,
}

impl SelectDate {
    pub fn new() -> Self {
        let date = Local::now().date_naive();
        Self { date }
    }

    pub fn date(&self) -> &NaiveDate {
        &self.date
    }

    pub fn set_date(&mut self, date: NaiveDate) {
        self.date = date;
    }
}

///侧边栏收起和打开状态,由sidebar和titilebar共享.
/// 其中titlebar更新,sidebar读取.
pub struct SideBarCtrl {
    collapsed: bool,
}

impl SideBarCtrl {
    pub fn new() -> Self {
        Self { collapsed: false }
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn collapse(&mut self) {
        self.collapsed = !self.collapsed;
    }
}

///翻页控制,上一页,下一页.
/// mian_content下的三个视图监听
/// titlebar的翻页控件来写
pub struct PagingCtrl {
    pub delta: i64,
}

impl PagingCtrl {
    pub fn new() -> Self {
        Self { delta: 0 }
    }

    pub fn paging(&mut self, delta: i64) {
        self.delta = delta;
    }
}
