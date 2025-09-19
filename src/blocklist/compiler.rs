use crate::error::Result;
use crate::models::BlocklistFormat;
use std::collections::HashSet;

pub fn compile_to_format(domains: &HashSet<String>, format: &BlocklistFormat) -> Result<String> {
    let mut output = String::new();
    
    // Add header
    add_header(&mut output, format, domains.len());
    
    // Convert domains to the requested format
    let mut sorted_domains: Vec<&String> = domains.iter().collect();
    sorted_domains.sort();
    
    match format {
        BlocklistFormat::Domains => compile_domains_format(&mut output, &sorted_domains),
        BlocklistFormat::Hosts => compile_hosts_format(&mut output, &sorted_domains),
        BlocklistFormat::Adblock => compile_adblock_format(&mut output, &sorted_domains),
        BlocklistFormat::Dnsmasq => compile_dnsmasq_format(&mut output, &sorted_domains),
        BlocklistFormat::Wildcard => compile_wildcard_format(&mut output, &sorted_domains),
        BlocklistFormat::Rpz => compile_rpz_format(&mut output, &sorted_domains),
    }
    
    Ok(output)
}

fn add_header(output: &mut String, format: &BlocklistFormat, count: usize) {
    let now = chrono::Utc::now();
    let comment_char = match format {
        BlocklistFormat::Adblock => "!",
        BlocklistFormat::Rpz => ";",
        _ => "#",
    };
    
    output.push_str(&format!("{} Title: HaGeZi Compiled DNS Blocklist\n", comment_char));
    output.push_str(&format!("{} Description: Compiled blocklist from HaGeZi API\n", comment_char));
    output.push_str(&format!("{} Homepage: https://github.com/hagezi/dns-blocklists\n", comment_char));
    output.push_str(&format!("{} Generated: {}\n", comment_char, now.format("%d %b %Y %H:%M UTC")));
    output.push_str(&format!("{} Format: {}\n", comment_char, format.as_str()));
    output.push_str(&format!("{} Entries: {}\n", comment_char, count));
    
    if matches!(format, BlocklistFormat::Adblock) {
        output.push_str("[Adblock Plus]\n");
    }
    
    output.push_str(&format!("{}\n", comment_char));
}

fn compile_domains_format(output: &mut String, domains: &[&String]) {
    for domain in domains {
        output.push_str(domain);
        output.push('\n');
    }
}

fn compile_hosts_format(output: &mut String, domains: &[&String]) {
    for domain in domains {
        output.push_str(&format!("0.0.0.0 {}\n", domain));
    }
}

fn compile_adblock_format(output: &mut String, domains: &[&String]) {
    for domain in domains {
        output.push_str(&format!("||{}^\n", domain));
    }
}

fn compile_dnsmasq_format(output: &mut String, domains: &[&String]) {
    for domain in domains {
        output.push_str(&format!("server=/{}/\n", domain));
    }
}

fn compile_wildcard_format(output: &mut String, domains: &[&String]) {
    for domain in domains {
        output.push_str(&format!("*.{}\n", domain));
    }
}

fn compile_rpz_format(output: &mut String, domains: &[&String]) {
    // Add RPZ header
    output.push_str("$TTL 60\n");
    output.push_str("@ IN SOA localhost. root.localhost. (\n");
    output.push_str("    1 ; serial\n");
    output.push_str("    3h ; refresh\n");
    output.push_str("    1h ; retry\n");
    output.push_str("    1w ; expire\n");
    output.push_str("    1h ; minimum\n");
    output.push_str(")\n");
    output.push_str("    IN NS localhost.\n");
    output.push('\n');
    
    for domain in domains {
        output.push_str(&format!("{} CNAME .\n", domain));
    }
}

pub fn merge_blocklists(contents: &[String], format: &BlocklistFormat) -> Result<String> {
    let mut all_domains = HashSet::new();
    
    for content in contents {
        let domains = crate::blocklist::parser::parse_blocklist(content, format)?;
        all_domains.extend(domains);
    }
    
    compile_to_format(&all_domains, format)
}

pub fn deduplicate_domains(domains: &HashSet<String>) -> HashSet<String> {
    let mut deduped = HashSet::new();
    let mut sorted_domains: Vec<&String> = domains.iter().collect();
    sorted_domains.sort_by(|a, b| a.len().cmp(&b.len()));
    
    for domain in sorted_domains {
        let mut is_subdomain = false;
        
        // Check if this domain is a subdomain of any already added domain
        for existing in &deduped {
            if domain != existing && domain.ends_with(&format!(".{}", existing)) {
                is_subdomain = true;
                break;
            }
        }
        
        if !is_subdomain {
            // Remove any existing domains that are subdomains of this one
            let domain_suffix = format!(".{}", domain);
            deduped.retain(|existing: &String| {
                !(existing != domain && existing.ends_with(&domain_suffix))
            });
            deduped.insert(domain.clone());
        }
    }
    
    deduped
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compile_hosts_format() {
        let mut domains = HashSet::new();
        domains.insert("example.com".to_string());
        domains.insert("test.com".to_string());
        
        let result = compile_to_format(&domains, &BlocklistFormat::Hosts).unwrap();
        
        assert!(result.contains("0.0.0.0 example.com"));
        assert!(result.contains("0.0.0.0 test.com"));
        assert!(result.contains("# Title: HaGeZi Compiled DNS Blocklist"));
    }
    
    #[test]
    fn test_compile_adblock_format() {
        let mut domains = HashSet::new();
        domains.insert("example.com".to_string());
        domains.insert("test.com".to_string());
        
        let result = compile_to_format(&domains, &BlocklistFormat::Adblock).unwrap();
        
        assert!(result.contains("||example.com^"));
        assert!(result.contains("||test.com^"));
        assert!(result.contains("[Adblock Plus]"));
    }
    
    #[test]
    fn test_deduplicate_domains() {
        let mut domains = HashSet::new();
        domains.insert("example.com".to_string());
        domains.insert("sub.example.com".to_string());
        domains.insert("test.com".to_string());
        domains.insert("another.test.com".to_string());
        
        let deduped = deduplicate_domains(&domains);
        
        assert_eq!(deduped.len(), 2);
        assert!(deduped.contains("example.com"));
        assert!(deduped.contains("test.com"));
        assert!(!deduped.contains("sub.example.com"));
        assert!(!deduped.contains("another.test.com"));
    }
}