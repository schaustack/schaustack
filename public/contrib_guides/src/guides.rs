include!(concat!(env!("OUT_DIR"), "/guides.rs"));

pub fn all() -> &'static [(&'static str, &'static str)] {
    GUIDES
}
