use crate::error::Result;
use crate::models::{BlocklistFormat, BlocklistInfo};
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::HashSet;

pub fn parse_header(content: &str) -> Result<BlocklistInfo> {
    let lines: Vec<&str> = content.lines().take(20).collect(); // Only check first 20 lines
    
    let mut title = String::new();
    let mut description = String::new();
    let mut homepage = String::new();
    let mut license = String::new();
    let mut issues = String::new();
    let mut expires = String::new();
    let mut last_modified = Utc::now();
    let mut version = String::new();
    let mut syntax = String::new();
    let mut entries = 0u32;
    
    for line in lines {
        let line = line.trim();
        
        if line.starts_with("# Title:") || line.starts_with("! Title:") {
            title = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Description:") || line.starts_with("! Description:") {
            description = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Homepage:") || line.starts_with("! Homepage:") {
            homepage = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# License:") || line.starts_with("! License:") {
            license = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Issues:") || line.starts_with("! Issues:") {
            issues = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Expires:") || line.starts_with("! Expires:") {
            expires = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Last modified:") || line.starts_with("! Last modified:") {
            let date_str = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
            if let Ok(parsed_date) = DateTime::parse_from_str(&format!("{} +0000", date_str), "%d %b %Y %H:%M %Z") {
                last_modified = parsed_date.with_timezone(&Utc);
            }
        } else if line.starts_with("# Version:") || line.starts_with("! Version:") {
            version = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Syntax:") || line.starts_with("! Syntax:") {
            syntax = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
        } else if line.starts_with("# Number of entries:") || line.starts_with("! Number of entries:") {
            let entries_str = line.split(':').skip(1).collect::<Vec<_>>().join(":").trim().to_string();
            entries = entries_str.parse().unwrap_or(0);
        }
    }
    
    // Set defaults if not found
    if title.is_empty() {
        title = "HaGeZi DNS Blocklist".to_string();
    }
    if homepage.is_empty() {
        homepage = "https://github.com/hagezi/dns-blocklists".to_string();
    }
    if syntax.is_empty() {
        syntax = "Domains".to_string();
    }
    
    Ok(BlocklistInfo {
        title,
        description,
        homepage,
        license,
        issues,
        expires,
        last_modified,
        version,
        syntax,
        entries,
    })
}

pub fn parse_blocklist(content: &str, format: &BlocklistFormat) -> Result<HashSet<String>> {
    let mut domains = HashSet::new();
    
    match format {
        BlocklistFormat::Domains => parse_domains_format(content, &mut domains)?,
        BlocklistFormat::Hosts => parse_hosts_format(content, &mut domains)?,
        BlocklistFormat::Adblock => parse_adblock_format(content, &mut domains)?,
        BlocklistFormat::Dnsmasq => parse_dnsmasq_format(content, &mut domains)?,
        BlocklistFormat::Wildcard => parse_wildcard_format(content, &mut domains)?,
        BlocklistFormat::Rpz => parse_rpz_format(content, &mut domains)?,
    }
    
    Ok(domains)
}

fn parse_domains_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        
        if is_valid_domain(line) {
            domains.insert(line.to_string());
        }
    }
    Ok(())
}

fn parse_hosts_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        
        // Hosts format: "0.0.0.0 domain.com" or "127.0.0.1 domain.com"
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let domain = parts[1];
            if is_valid_domain(domain) {
                domains.insert(domain.to_string());
            }
        }
    }
    Ok(())
}

fn parse_adblock_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('!') || line.starts_with('[') {
            continue;
        }
        
        // Adblock format: "||domain.com^"
        if line.starts_with("||") && line.ends_with('^') {
            let domain = &line[2..line.len()-1];
            if is_valid_domain(domain) {
                domains.insert(domain.to_string());
            }
        }
    }
    Ok(())
}

fn parse_dnsmasq_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        
        // DNSMasq format: "server=/domain.com/"
        if line.starts_with("server=/") && line.ends_with('/') {
            let domain = &line[8..line.len()-1];
            if is_valid_domain(domain) {
                domains.insert(domain.to_string());
            }
        }
    }
    Ok(())
}

fn parse_wildcard_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        
        // Wildcard format: "*.domain.com" or just "domain.com"
        let domain = if line.starts_with("*.") {
            &line[2..]
        } else {
            line
        };
        
        if is_valid_domain(domain) {
            domains.insert(domain.to_string());
        }
    }
    Ok(())
}

fn parse_rpz_format(content: &str, domains: &mut HashSet<String>) -> Result<()> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('$') {
            continue;
        }
        
        // RPZ format: "domain.com CNAME ."
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 && parts[1] == "CNAME" && parts[2] == "." {
            let domain = parts[0];
            if is_valid_domain(domain) {
                domains.insert(domain.to_string());
            }
        }
    }
    Ok(())
}

fn is_valid_domain(domain: &str) -> bool {
    if domain.is_empty() || domain.len() > 253 {
        return false;
    }
    
    // Basic domain validation regex
    let domain_regex = Regex::new(r"^[a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?(\.[a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?)*$").unwrap();
    domain_regex.is_match(domain)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_domain_validation() {
        assert!(is_valid_domain("example.com"));
        assert!(is_valid_domain("sub.example.com"));
        assert!(is_valid_domain("test-domain.co.uk"));
        assert!(!is_valid_domain(""));
        assert!(!is_valid_domain(".example.com"));
        assert!(!is_valid_domain("example.com."));
        assert!(!is_valid_domain("example..com"));
    }
    
    #[test]
    fn test_parse_hosts_format() {
        let content = r#"
# Comment line
0.0.0.0 example.com
127.0.0.1 test.com
0.0.0.0 invalid..domain
        "#;
        
        let mut domains = HashSet::new();
        parse_hosts_format(content, &mut domains).unwrap();
        
        assert_eq!(domains.len(), 2);
        assert!(domains.contains("example.com"));
        assert!(domains.contains("test.com"));
    }
    
    #[test]
    fn test_parse_adblock_format() {
        let content = r#"
[Adblock Plus]
! Comment
||example.com^
||test.com^
||invalid..domain^
        "#;
        
        let mut domains = HashSet::new();
        parse_adblock_format(content, &mut domains).unwrap();
        
        assert_eq!(domains.len(), 2);
        assert!(domains.contains("example.com"));
        assert!(domains.contains("test.com"));
    }
}