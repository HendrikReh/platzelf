//! Screens the screenshot tool can open directly.
use super::{Screen, tab};

impl Screen {
    pub fn preview(&mut self, mode: &str) {
        match mode {
            "career" => self.page = tab::CAREER,
            "week" | "village" | "years" | "sacked" | "story" => self.page = tab::WEEK,
            "match" => self.page = tab::MATCH,
            "squad" => self.page = tab::SQUAD,
            "person" => {
                self.page = tab::SQUAD;
                self.squad_tab = 1;
                self.detail = 3;
            }
            "market" | "contracts" => {
                self.page = tab::SQUAD;
                self.squad_tab = 2;
                self.market_tab = usize::from(mode == "contracts");
            }
            "table" | "scorers" => {
                self.page = tab::LEAGUE;
                self.tab = usize::from(mode == "scorers");
            }
            "board" | "grounds" | "campus" | "club" | "rivals" | "history" => {
                self.page = tab::CLUB;
                self.club_tab = match mode {
                    "board" => 0,
                    "grounds" | "campus" => 1,
                    "club" => 2,
                    "rivals" => 3,
                    _ => 4,
                };
            }
            "seasons" | "records" | "greats" | "people" => {
                self.page = tab::CLUB;
                self.club_tab = 4;
                self.book = match mode {
                    "seasons" => 0,
                    "records" => 1,
                    "greats" => 2,
                    _ => 3,
                };
            }
            "cup" => {
                self.page = tab::LEAGUE;
                self.european = false;
                self.cup = true;
                self.cup_round = 1;
            }
            "europe" => {
                self.page = tab::LEAGUE;
                self.european = true;
                self.euro_round = 0;
            }
            "groups" | "trend" | "growth" => {
                self.page = tab::TRAINING;
                self.training_tab = match mode {
                    "groups" => 1,
                    "trend" => 2,
                    _ => 3,
                };
                self.trainee = 5;
            }
            "performance" | "load" => {
                self.page = tab::SQUAD;
                self.squad_tab = 1;
                self.detail = if mode == "load" { 2 } else { 1 };
                self.attribute = 15;
            }
            "events" => {
                self.page = tab::MATCH;
                self.panel = 3;
                self.heat = true;
                self.layer = 3;
            }
            _ => {}
        }
    }
}
