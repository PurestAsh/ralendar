mod model;
mod sqllite;

use std::cell::Cell;

use chrono::NaiveDate;
use chrono::NaiveTime;
use gpui_kit::Global;
use gpui_kit::component::date_picker::DateTime;
pub use model::Cal;
pub use model::Category;
pub use model::Event;
pub use sqllite::CalendarDb;

pub struct Backend {
    db: CalendarDb,
    count: Cell<u32>,
}

impl Global for Backend {}

impl Backend {
    pub fn new() -> Self {
        Self {
            db: CalendarDb::new(),
            count: Cell::new(0),
        }
    }

    pub fn get_categories(&self) -> Vec<Category> {
        self.db.get_categories()
    }

    /// 根据日期和日程 ID 查询日程，转发到数据库层
    pub fn get_event_by_date(
        &self,
        id: i64,
        date: NaiveDate,
    ) -> Option<Event> {
        self.db.get_event_by_date(id, date)
    }

    ///获取这一天的数据
    pub fn get_event(&self, date: NaiveDate) -> Vec<Event> {
        self.db.get_event(date)
    }

    pub fn day_event_filtered(
        &self,
        start_date: &NaiveDate,
        end_date: &NaiveDate,
        cats_id: &Vec<i64>,
    ) -> Vec<Event> {
        // println!("日查询接口次数:{}", self.count.get());
        self.count.set(self.count.get() + 1);
        self.db.day_event_filtered(start_date, end_date, cats_id)
    }

    pub fn save_event(
        &self,
        calendar_index: u32,
        calendar: &str,
        title: &str,
        all_day: bool,
        start_time: DateTime,
        end_time: DateTime,
        description: &str,
        color: u32,
    ) {
        if let DateTime::Single(Some(start_t)) = start_time {
            if let DateTime::Single(Some(end_t)) = end_time {
                let start_date = start_t.date();
                let end_date = end_t.date();
                let start_time;
                let end_time;
                if all_day {
                    start_time = None;
                    end_time = None;
                } else {
                    start_time = Some(start_t.time());
                    end_time = Some(end_t.time());
                }

                self.db
                    .add_event(
                        calendar_index,
                        calendar,
                        title,
                        start_date,
                        start_time,
                        end_date,
                        end_time,
                        color,
                        all_day,
                        Cal::None,
                        if description.is_empty() {
                            None
                        } else {
                            Some(&description)
                        },
                    )
                    .unwrap();
            }
        }
    }

    ///用来给数据导入工具使用的。
    pub fn add_event(
        &self,
        category_id: u32,
        category_name: &str,
        title: &str,
        start_date: NaiveDate,
        start_time: Option<NaiveTime>,
        end_date: NaiveDate,
        end_time: Option<NaiveTime>,
        color: u32,
        all_day: bool,
        cal: Cal,
        description: Option<&str>,
    ) {
        self.db
            .add_event(
                category_id,
                category_name,
                title,
                start_date,
                start_time,
                end_date,
                end_time,
                color,
                all_day,
                cal,
                description,
            )
            .unwrap();
    }
}
