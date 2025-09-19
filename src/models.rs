use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BlocklistLevel {
    Light,
    Normal,
    Pro,
    ProPlus,
    Ultimate,
}

impl BlocklistLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            BlocklistLevel::Light => "light",
            BlocklistLevel::Normal => "multi",
            BlocklistLevel::Pro => "pro",
            BlocklistLevel::ProPlus => "pro.plus",
            BlocklistLevel::Ultimate => "ultimate",
        }
    }
    
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "light" => Some(BlocklistLevel::Light),
            "normal" | "multi" => Some(BlocklistLevel::Normal),
            "pro" => Some(BlocklistLevel::Pro),
            "pro.plus" | "proplus" | "pro++" => Some(BlocklistLevel::ProPlus),
            "ultimate" => Some(BlocklistLevel::Ultimate),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BlocklistFormat {
    Domains,
    Hosts,
    Adblock,
    Dnsmasq,
    Wildcard,
    Rpz,
}

impl BlocklistFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            BlocklistFormat::Domains => "domains",
            BlocklistFormat::Hosts => "hosts",
            BlocklistFormat::Adblock => "adblock",
            BlocklistFormat::Dnsmasq => "dnsmasq",
            BlocklistFormat::Wildcard => "wildcard",
            BlocklistFormat::Rpz => "rpz",
        }
    }
    
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "domains" => Some(BlocklistFormat::Domains),
            "hosts" => Some(BlocklistFormat::Hosts),
            "adblock" => Some(BlocklistFormat::Adblock),
            "dnsmasq" => Some(BlocklistFormat::Dnsmasq),
            "wildcard" => Some(BlocklistFormat::Wildcard),
            "rpz" => Some(BlocklistFormat::Rpz),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpecialList {
    Fake,
    PopupAds,
    ThreatIntelligence,
    NewlyRegistered,
    DohBypass,
    DynamicDns,
    BadwareHoster,
    UrlShortener,
    MostAbusedTlds,
    AntiPiracy,
    Gambling,
    Nsfw,
    Native,
}

impl SpecialList {
    pub fn as_str(&self) -> &'static str {
        match self {
            SpecialList::Fake => "fake",
            SpecialList::PopupAds => "popupads",
            SpecialList::ThreatIntelligence => "tif",
            SpecialList::NewlyRegistered => "nrd",
            SpecialList::DohBypass => "doh",
            SpecialList::DynamicDns => "dyndns",
            SpecialList::BadwareHoster => "hoster",
            SpecialList::UrlShortener => "urlshortener",
            SpecialList::MostAbusedTlds => "tlds",
            SpecialList::AntiPiracy => "piracy",
            SpecialList::Gambling => "gambling",
            SpecialList::Nsfw => "nsfw",
            SpecialList::Native => "native",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlocklistInfo {
    pub title: String,
    pub description: String,
    pub homepage: String,
    pub license: String,
    pub issues: String,
    pub expires: String,
    pub last_modified: DateTime<Utc>,
    pub version: String,
    pub syntax: String,
    pub entries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlocklistResponse {
    pub info: BlocklistInfo,
    pub content: String,
    pub format: BlocklistFormat,
    pub level: Option<BlocklistLevel>,
    pub special: Option<SpecialList>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BlocklistRequest {
    pub level: Option<BlocklistLevel>,
    pub format: BlocklistFormat,
    pub special: Option<SpecialList>,
    pub custom_domains: Option<Vec<String>>,
    pub exclude_domains: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PiholeFormat {
    pub content: String,
    pub format: String,
    pub entries: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiStatus {
    pub status: String,
    pub version: String,
    pub uptime: u64,
    pub available_lists: HashMap<String, Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompileRequest {
    pub lists: Vec<BlocklistRequest>,
    pub output_format: BlocklistFormat,
    pub deduplicate: Option<bool>,
    pub compress: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompileResponse {
    pub content: String,
    pub format: BlocklistFormat,
    pub total_entries: u32,
    pub unique_entries: u32,
    pub compilation_time: f64,
}