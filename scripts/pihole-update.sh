#!/bin/bash

# Pi-hole HaGeZi Blocklist Update Script
# This script fetches blocklists from the HaGeZi API and updates Pi-hole

set -e

# Configuration
HAGEZI_API_URL="${HAGEZI_API_URL:-http://localhost:3000}"
PIHOLE_GRAVITY_DB="${PIHOLE_GRAVITY_DB:-/etc/pihole/gravity.db}"
PIHOLE_CUSTOM_LIST="${PIHOLE_CUSTOM_LIST:-/etc/pihole/custom.list}"
BLOCKLIST_LEVEL="${BLOCKLIST_LEVEL:-normal}"
BLOCKLIST_FORMAT="${BLOCKLIST_FORMAT:-domains}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%Y-%m-%d %H:%M:%S')]${NC} $1"
}

warn() {
    echo -e "${YELLOW}[$(date +'%Y-%m-%d %H:%M:%S')] WARNING:${NC} $1"
}

error() {
    echo -e "${RED}[$(date +'%Y-%m-%d %H:%M:%S')] ERROR:${NC} $1"
    exit 1
}

# Check if HaGeZi API is available
check_api() {
    log "Checking HaGeZi API availability..."
    if ! curl -s -f "${HAGEZI_API_URL}/health" > /dev/null; then
        error "HaGeZi API is not available at ${HAGEZI_API_URL}"
    fi
    log "HaGeZi API is available"
}

# Fetch blocklist from API
fetch_blocklist() {
    local level="$1"
    local format="$2"
    local output_file="$3"
    
    log "Fetching ${level} blocklist in ${format} format..."
    
    local url="${HAGEZI_API_URL}/api/blocklist/${level}?format=${format}"
    
    if curl -s -f "$url" -o "$output_file"; then
        local count=$(wc -l < "$output_file")
        log "Successfully fetched blocklist with ${count} entries"
    else
        error "Failed to fetch blocklist from ${url}"
    fi
}

# Update Pi-hole gravity database
update_pihole_gravity() {
    local blocklist_file="$1"
    
    log "Updating Pi-hole gravity database..."
    
    # Backup current gravity database
    if [ -f "$PIHOLE_GRAVITY_DB" ]; then
        cp "$PIHOLE_GRAVITY_DB" "${PIHOLE_GRAVITY_DB}.backup.$(date +%s)"
        log "Backed up gravity database"
    fi
    
    # Add domains to Pi-hole (this would require Pi-hole API integration)
    # For now, we'll add to custom list
    if [ -f "$PIHOLE_CUSTOM_LIST" ]; then
        cp "$PIHOLE_CUSTOM_LIST" "${PIHOLE_CUSTOM_LIST}.backup.$(date +%s)"
    fi
    
    # Convert domains format to Pi-hole format if needed
    if [ "$BLOCKLIST_FORMAT" = "domains" ]; then
        # Pi-hole expects one domain per line, which is already the domains format
        cp "$blocklist_file" "$PIHOLE_CUSTOM_LIST"
    else
        warn "Format ${BLOCKLIST_FORMAT} may need conversion for Pi-hole"
        cp "$blocklist_file" "$PIHOLE_CUSTOM_LIST"
    fi
    
    log "Updated Pi-hole custom list"
}

# Restart Pi-hole services
restart_pihole() {
    log "Restarting Pi-hole services..."
    
    # Try different methods to restart Pi-hole
    if command -v pihole > /dev/null; then
        pihole restartdns
        log "Restarted Pi-hole DNS service"
    elif systemctl is-active --quiet pihole-FTL; then
        systemctl restart pihole-FTL
        log "Restarted pihole-FTL service"
    else
        warn "Could not restart Pi-hole services automatically"
        warn "Please restart Pi-hole manually: pihole restartdns"
    fi
}

# Main execution
main() {
    log "Starting Pi-hole HaGeZi blocklist update..."
    
    # Create temporary file for blocklist
    local temp_file=$(mktemp)
    trap "rm -f $temp_file" EXIT
    
    # Check API availability
    check_api
    
    # Fetch blocklist
    fetch_blocklist "$BLOCKLIST_LEVEL" "$BLOCKLIST_FORMAT" "$temp_file"
    
    # Update Pi-hole
    update_pihole_gravity "$temp_file"
    
    # Restart Pi-hole
    restart_pihole
    
    log "Pi-hole HaGeZi blocklist update completed successfully!"
}

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --api-url)
            HAGEZI_API_URL="$2"
            shift 2
            ;;
        --level)
            BLOCKLIST_LEVEL="$2"
            shift 2
            ;;
        --format)
            BLOCKLIST_FORMAT="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --api-url URL     HaGeZi API URL (default: http://localhost:3000)"
            echo "  --level LEVEL     Blocklist level: light, normal, pro, proplus, ultimate (default: normal)"
            echo "  --format FORMAT   Blocklist format: domains, hosts, adblock, etc. (default: domains)"
            echo "  --help           Show this help message"
            echo ""
            echo "Environment variables:"
            echo "  HAGEZI_API_URL           HaGeZi API URL"
            echo "  PIHOLE_GRAVITY_DB        Pi-hole gravity database path"
            echo "  PIHOLE_CUSTOM_LIST       Pi-hole custom list path"
            echo "  BLOCKLIST_LEVEL          Blocklist level"
            echo "  BLOCKLIST_FORMAT         Blocklist format"
            exit 0
            ;;
        *)
            error "Unknown option: $1"
            ;;
    esac
done

# Run main function
main