#!/bin/bash
#
# Branch Cleanup Script for ServoIPC
#
# This script:
# 1. Merges the UDS feature branch to main
# 2. Creates a PR if direct merge fails
# 3. Cleans up all old branches (dependabot, claude, etc.)
#
# Usage:
#   ./cleanup_branches.sh
#
# Requirements:
#   - gh CLI installed and authenticated
#   - git configured with push access
#

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

# Configuration
FEATURE_BRANCH="claude/plan-servo-ui-improvements-01FPUKMBpXtfdhXhqH4iekKc"
MAIN_BRANCH="main"

echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  ${BOLD}ServoIPC Branch Cleanup${NC}"
echo -e "${CYAN}================================================${NC}"
echo

# Check for gh CLI
if ! command -v gh &> /dev/null; then
    echo -e "${RED}Error: gh CLI not found${NC}"
    echo "Install it from: https://cli.github.com/"
    exit 1
fi

# Check gh auth
if ! gh auth status &> /dev/null; then
    echo -e "${RED}Error: gh CLI not authenticated${NC}"
    echo "Run: gh auth login"
    exit 1
fi

echo -e "${GREEN}✓ gh CLI ready${NC}"
echo

# Fetch latest
echo -e "${BLUE}Fetching latest from remote...${NC}"
git fetch --all --prune
echo

# Check if feature branch has unmerged commits
echo -e "${BLUE}Checking for unmerged commits...${NC}"
git checkout $MAIN_BRANCH
git pull origin $MAIN_BRANCH

UNMERGED=$(git log origin/$MAIN_BRANCH..origin/$FEATURE_BRANCH --oneline 2>/dev/null || echo "")

if [ -n "$UNMERGED" ]; then
    echo -e "${YELLOW}Unmerged commits found:${NC}"
    echo "$UNMERGED"
    echo

    echo -e "${BLUE}Creating PR to merge feature branch...${NC}"

    # Check if PR already exists
    EXISTING_PR=$(gh pr list --head "$FEATURE_BRANCH" --state open --json number --jq '.[0].number' 2>/dev/null || echo "")

    if [ -n "$EXISTING_PR" ]; then
        echo -e "${YELLOW}PR #$EXISTING_PR already exists${NC}"
        echo -e "View at: $(gh pr view $EXISTING_PR --json url --jq '.url')"
    else
        # Create new PR
        gh pr create \
            --base "$MAIN_BRANCH" \
            --head "$FEATURE_BRANCH" \
            --title "UDS Implementation: Transport fixes and test suite" \
            --body "$(cat <<'EOF'
## Summary
Final UDS implementation changes including:

- Fix UDS URL handling to preserve transport info through request pipeline
- Remove hostname mapping - use direct file paths
- Add comprehensive test suite (57 unit tests, 14 integration tests)

## Changes
- `transport.rs`: Add MallocSizeOf derive for Request compatibility
- `transport_url.rs`: Update socket path extraction for paths without extensions
- `request.rs`: Transport fields flow through pipeline
- `http_loader.rs`: Use request.transport directly instead of re-parsing
- New test files and demo scripts

## Test Results
- 57 unit tests passing
- 14 Python integration tests passing
- Demo scripts for headless and GUI testing
EOF
)"

        NEW_PR=$(gh pr list --head "$FEATURE_BRANCH" --state open --json number --jq '.[0].number')
        echo -e "${GREEN}Created PR #$NEW_PR${NC}"
    fi

    echo
    echo -e "${YELLOW}Merge the PR before continuing with cleanup.${NC}"
    read -p "Press Enter after PR is merged (or Ctrl+C to exit)..."

    # Refresh
    git fetch --all --prune
    git pull origin $MAIN_BRANCH
fi

echo -e "${GREEN}✓ Feature branch merged${NC}"
echo

# List branches to delete
echo -e "${BLUE}Branches to delete:${NC}"
echo

BRANCHES_TO_DELETE=""

# Get all remote branches except main
for branch in $(git branch -r | grep -v "HEAD" | grep -v "origin/$MAIN_BRANCH" | sed 's/origin\///' | sort); do
    echo -e "  ${RED}✗${NC} $branch"
    BRANCHES_TO_DELETE="$BRANCHES_TO_DELETE $branch"
done

echo
echo -e "${YELLOW}This will delete ALL branches listed above.${NC}"
read -p "Continue? (y/N) " -n 1 -r
echo

if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo -e "${YELLOW}Aborted${NC}"
    exit 0
fi

echo
echo -e "${BLUE}Deleting branches...${NC}"

# Delete each branch
for branch in $BRANCHES_TO_DELETE; do
    echo -n "  Deleting $branch... "

    # Delete remote branch
    if git push origin --delete "$branch" 2>/dev/null; then
        echo -e "${GREEN}done${NC}"
    else
        echo -e "${YELLOW}skipped (may not exist)${NC}"
    fi

    # Delete local branch if exists
    git branch -D "$branch" 2>/dev/null || true
done

echo
echo -e "${BLUE}Cleaning up local branches...${NC}"

# Delete all local branches except main
for branch in $(git branch | grep -v "^\*" | grep -v "$MAIN_BRANCH" | tr -d ' '); do
    echo -n "  Deleting local $branch... "
    git branch -D "$branch" 2>/dev/null && echo -e "${GREEN}done${NC}" || echo -e "${YELLOW}skipped${NC}"
done

# Final cleanup
echo
echo -e "${BLUE}Final cleanup...${NC}"
git checkout $MAIN_BRANCH
git pull origin $MAIN_BRANCH
git remote prune origin

echo
echo -e "${GREEN}================================================${NC}"
echo -e "${GREEN}  Cleanup Complete!${NC}"
echo -e "${GREEN}================================================${NC}"
echo
echo -e "Remaining branches:"
git branch -a
echo
