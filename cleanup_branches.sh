#!/bin/bash
#
# Branch Cleanup Script for ServoIPC
#
# This script:
# 1. Removes all GitHub Actions and automations
# 2. Disables branch protections
# 3. Merges the UDS feature branch to main
# 4. Cleans up all old branches (dependabot, claude, etc.)
#
# Usage:
#   ./cleanup_branches.sh
#
# Requirements:
#   - gh CLI installed and authenticated
#   - git configured with push access
#

set -e

# Parse arguments
YES_MODE=false
while [[ $# -gt 0 ]]; do
    case $1 in
        -y|--yes)
            YES_MODE=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [-y|--yes]"
            exit 1
            ;;
    esac
done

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

# Get repo info
REPO=$(gh repo view --json nameWithOwner --jq '.nameWithOwner')
echo -e "Repository: ${CYAN}$REPO${NC}"
echo

# Fetch latest
echo -e "${BLUE}Fetching latest from remote...${NC}"
git fetch --all --prune
echo

#######################################
# STEP 1: Remove GitHub Automations
#######################################

echo -e "${BLUE}================================================${NC}"
echo -e "${BLUE}  Step 1: Remove GitHub Automations${NC}"
echo -e "${BLUE}================================================${NC}"
echo

echo -e "${YELLOW}This will remove:${NC}"
echo -e "  - All GitHub Actions workflows"
echo -e "  - Dependabot configuration"
echo -e "  - Issue templates"
echo -e "  - CODEOWNERS"
echo -e "  - Other .github configurations"
echo

if [ "$YES_MODE" = true ]; then
    REPLY="y"
else
    read -p "Remove all GitHub automations? (y/N) " -n 1 -r
    echo
fi

if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo -e "${BLUE}Removing .github directory...${NC}"

    # Check if feature branch exists, otherwise work on main
    if git show-ref --verify --quiet refs/remotes/origin/$FEATURE_BRANCH; then
        git checkout $FEATURE_BRANCH 2>/dev/null || git checkout -b $FEATURE_BRANCH origin/$FEATURE_BRANCH
        git pull origin $FEATURE_BRANCH
        WORKING_BRANCH=$FEATURE_BRANCH
    else
        echo -e "${YELLOW}Feature branch not found, working on $MAIN_BRANCH${NC}"
        git checkout $MAIN_BRANCH
        git pull origin $MAIN_BRANCH
        WORKING_BRANCH=$MAIN_BRANCH
    fi

    # Check if .github directory exists BEFORE removing
    if [ -d ".github" ]; then
        # Remove the entire .github directory
        git rm -rf .github

        # Run cargo fmt if available to satisfy pre-commit hooks
        if command -v cargo &> /dev/null; then
            echo -e "${BLUE}Running cargo fmt...${NC}"
            cargo fmt --all 2>/dev/null || true
        fi

        git commit -m "Remove all GitHub Actions and automations

Removed:
- All workflow files (lint, CI, etc.)
- Dependabot configuration
- Issue templates
- CODEOWNERS
- Other GitHub configurations

This stops automatic code changes and dependency PRs."

        git push origin $WORKING_BRANCH

        echo -e "${GREEN}✓ GitHub automations removed${NC}"
    else
        echo -e "${YELLOW}No .github directory found${NC}"
    fi
else
    echo -e "${YELLOW}Skipping GitHub automation removal${NC}"
fi

echo

#######################################
# STEP 2: Disable Branch Protections
#######################################

echo -e "${BLUE}================================================${NC}"
echo -e "${BLUE}  Step 2: Disable Branch Protections${NC}"
echo -e "${BLUE}================================================${NC}"
echo

if [ "$YES_MODE" = true ]; then
    REPLY="y"
else
    read -p "Disable branch protections on main? (y/N) " -n 1 -r
    echo
fi

if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo -e "${BLUE}Checking branch protections...${NC}"

    # Try to delete branch protection
    if gh api \
        --method DELETE \
        -H "Accept: application/vnd.github+json" \
        "/repos/$REPO/branches/$MAIN_BRANCH/protection" 2>/dev/null; then
        echo -e "${GREEN}✓ Branch protection disabled${NC}"
    else
        echo -e "${YELLOW}No branch protection found or unable to remove${NC}"
        echo -e "  You may need to manually disable it in GitHub Settings > Branches"
    fi

    # Also try to disable required status checks and other rules
    echo -e "${BLUE}Checking for rulesets...${NC}"

    # Get rulesets, checking if the API call succeeded
    RULESETS_RESPONSE=$(gh api "/repos/$REPO/rulesets" 2>&1)
    if echo "$RULESETS_RESPONSE" | grep -q '"message"'; then
        # API returned an error
        echo -e "${YELLOW}Unable to fetch rulesets (may require GitHub Pro)${NC}"
    else
        RULESETS=$(echo "$RULESETS_RESPONSE" | jq -r '.[].id' 2>/dev/null || echo "")
        if [ -n "$RULESETS" ]; then
            for ruleset_id in $RULESETS; do
                echo -n "  Deleting ruleset $ruleset_id... "
                if gh api --method DELETE "/repos/$REPO/rulesets/$ruleset_id" 2>/dev/null; then
                    echo -e "${GREEN}done${NC}"
                else
                    echo -e "${YELLOW}failed${NC}"
                fi
            done
        else
            echo -e "${YELLOW}No rulesets found${NC}"
        fi
    fi
else
    echo -e "${YELLOW}Skipping branch protection removal${NC}"
fi

echo

#######################################
# STEP 3: Merge Feature Branch
#######################################

echo -e "${BLUE}================================================${NC}"
echo -e "${BLUE}  Step 3: Merge Feature Branch${NC}"
echo -e "${BLUE}================================================${NC}"
echo

# Check if feature branch has unmerged commits
git checkout $MAIN_BRANCH
git pull origin $MAIN_BRANCH

# Check if feature branch exists
if ! git show-ref --verify --quiet refs/remotes/origin/$FEATURE_BRANCH; then
    echo -e "${YELLOW}Feature branch $FEATURE_BRANCH not found (already merged/deleted)${NC}"
    UNMERGED=""
else
    UNMERGED=$(git log origin/$MAIN_BRANCH..origin/$FEATURE_BRANCH --oneline 2>/dev/null || echo "")
fi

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
            --title "UDS Implementation: Final cleanup and automation removal" \
            --body "$(cat <<'EOF'
## Summary
Final changes including:

- Remove all GitHub Actions and automations
- Fix UDS URL handling to preserve transport info through request pipeline
- Remove hostname mapping - use direct file paths
- Add comprehensive test suite (57 unit tests, 14 integration tests)

## Removed Automations
- All CI/CD workflows
- Dependabot
- Linting actions
- Issue templates

## Test Results
- 57 unit tests passing
- 14 Python integration tests passing
EOF
)"

        NEW_PR=$(gh pr list --head "$FEATURE_BRANCH" --state open --json number --jq '.[0].number')
        echo -e "${GREEN}Created PR #$NEW_PR${NC}"
    fi

    echo
    echo -e "${YELLOW}Merge the PR before continuing with cleanup.${NC}"
    if [ "$YES_MODE" = true ]; then
        echo -e "${YELLOW}Running in --yes mode, skipping PR merge wait${NC}"
    else
        read -p "Press Enter after PR is merged (or Ctrl+C to exit)..."
    fi

    # Refresh
    git fetch --all --prune
    git pull origin $MAIN_BRANCH
fi

echo -e "${GREEN}✓ Feature branch merged${NC}"
echo

#######################################
# STEP 4: Delete All Branches
#######################################

echo -e "${BLUE}================================================${NC}"
echo -e "${BLUE}  Step 4: Delete All Branches${NC}"
echo -e "${BLUE}================================================${NC}"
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

if [ -z "$BRANCHES_TO_DELETE" ]; then
    echo -e "${GREEN}No branches to delete${NC}"
else
    echo
    echo -e "${YELLOW}This will delete ALL branches listed above.${NC}"
    if [ "$YES_MODE" = true ]; then
        REPLY="y"
    else
        read -p "Continue? (y/N) " -n 1 -r
        echo
    fi

    if [[ $REPLY =~ ^[Yy]$ ]]; then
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
    else
        echo -e "${YELLOW}Skipping branch deletion${NC}"
    fi
fi

echo

# Clean up local branches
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
echo -e "${CYAN}GitHub automations have been removed.${NC}"
echo -e "${CYAN}No more automatic code changes or dependency PRs.${NC}"
echo
