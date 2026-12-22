#![forbid(unsafe_code)]

pub mod domain {
    pub mod agent;
    pub mod agent_state;
    pub mod attention;
    pub mod classify;
    pub mod metadata {
        pub mod model;
        pub mod pr;
        pub mod ticket;
        pub mod tokens;
    }
    pub mod presence;
    pub mod room;
    pub mod tool_summary;
    pub mod transcript;
}

pub mod source {
    pub mod background;
    pub mod discover;
    pub mod parse;
    pub mod tail;
    pub mod thread;
    pub mod track;
    pub mod watch;
}

pub mod scene {
    pub mod acts;
    pub mod anchor;
    pub mod avatar;
    pub mod camera;
    pub mod chair;
    pub mod course;
    pub mod desk;
    pub mod flame;
    pub mod floor;
    pub mod game_table;
    pub mod gesture;
    pub mod glow;
    pub mod growth;
    pub mod holiday;
    pub mod layout;
    pub mod palette;
    pub mod props;
    pub mod raster;
    pub mod render;
    pub mod room_frame;
    pub mod room_shell;
    pub mod route;
    pub mod settled;
    pub mod theme;
    pub mod tiers;
    pub mod uses;
    pub mod view;
    pub mod walk;
    pub mod walk_grid;
    pub mod walkway;
    pub mod zoom;
}

pub mod ui {
    pub mod ascii_office;
    pub mod column;
    pub mod divider;
    pub mod frame;
    pub mod input;
    pub mod office;
    pub mod pixel_office;
    pub mod rows;
    pub mod state;
    pub mod table;
    pub mod theme;
    pub mod update;
}

pub mod aidlc;
pub mod graphics;
pub mod open_url;
pub mod run;
pub mod shell;
pub mod text;

#[cfg(test)]
mod test_utils;
