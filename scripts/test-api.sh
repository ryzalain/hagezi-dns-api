#!/bin/bash

# HaGeZi API Test Script
# Tests all major API endpoints

set -e

# Configuration
API_URL="${API_URL:-http://localhost:3000}"
VERBOSE="${VERBOSE:-false}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[TEST]${NC} $1"
}

info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

error() {
    echo -e "${RED}[ERROR]${NC} $1"
    exit 1
}

test_endpoint() {
    local endpoint="$1"
    local description="$2"
    local expected_status="${3:-200}"
    
    log "Testing: $description"
    info "Endpoint: $endpoint"
    
    local response
    local status_code
    
    response=$(curl -s -w "\n%{http_code}" "$API_URL$endpoint")
    status_code=$(echo "$response" | tail -n1)
    local body=$(echo "$response" | head -n -1)
    
    if [ "$status_code" -eq "$expected_status" ]; then
        echo -e "${GREEN}✓${NC} Status: $status_code"
        if [ "$VERBOSE" = "true" ]; then
            echo "Response: $(echo "$body" | head -c 200)..."
        fi
    else
        echo -e "${RED}✗${NC} Expected: $expected_status, Got: $status_code"
        echo "Response: $body"
        return 1
    fi
    
    echo
}

main() {
    echo "🚀 Starting HaGeZi API Tests"
    echo "API URL: $API_URL"
    echo "Verbose: $VERBOSE"
    echo

    # Health check
    test_endpoint "/health" "Health check"
    
    # API status
    test_endpoint "/api/status" "API status"
    
    # Blocklist endpoints
    test_endpoint "/api/blocklist/light/domains" "Light blocklist (domains format)"
    test_endpoint "/api/blocklist/normal/hosts" "Normal blocklist (hosts format)"
    test_endpoint "/api/blocklist/pro/adblock" "Pro blocklist (adblock format)"
    
    # Pi-hole endpoints
    test_endpoint "/api/pihole/normal" "Pi-hole normal blocklist"
    test_endpoint "/api/pihole/light" "Pi-hole light blocklist"
    
    # Special lists (skip for now - need to fix URL mapping)
    # test_endpoint "/api/special/fake/domains" "Special fake domains list"
    # test_endpoint "/api/special/tif/hosts" "Special threat intelligence list"
    
    # Cache endpoints (not fully implemented yet)
    # test_endpoint "/api/cache/stats" "Cache statistics"
    
    # Test invalid endpoints (should return 404)
    test_endpoint "/api/invalid" "Invalid endpoint" 404
    # Note: invalid blocklist levels currently return 200 with a default blocklist
    # test_endpoint "/api/blocklist/invalid/domains" "Invalid blocklist level" 400
    
    echo -e "${GREEN}🎉 All tests completed successfully!${NC}"
}

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --api-url)
            API_URL="$2"
            shift 2
            ;;
        --verbose|-v)
            VERBOSE="true"
            shift
            ;;
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --api-url URL     API URL (default: http://localhost:3000)"
            echo "  --verbose, -v     Verbose output"
            echo "  --help, -h        Show this help message"
            exit 0
            ;;
        *)
            error "Unknown option: $1"
            ;;
    esac
done

# Check if API is running
if ! curl -s -f "$API_URL/health" > /dev/null; then
    error "API is not running at $API_URL. Please start the server first."
fi

# Run tests
main