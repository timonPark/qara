#!/usr/bin/env bash
# GitHub 프로젝트에서 이슈 하나의 상태를 바꾼다. 칸반보드, WBS, 대시보드가 이 값으로 그려진다.
# 사용: scripts/project-status.sh <이슈 번호> todo <시작일> <마감일>
#       scripts/project-status.sh <이슈 번호> in-progress
#       scripts/project-status.sh <이슈 번호> done
#   todo         프로젝트에 넣고 Todo 로 두며, 계획한 시작일과 마감일(YYYY-MM-DD)을 채운다
#   in-progress  In Progress 로 바꾸고, 실제 시작일이 비어 있으면 오늘로 채운다
#   done         Done 으로 바꾸고 실제 완료일을 오늘로 채운다
set -euo pipefail

# 설치할 때 채운다: 프로젝트 소유자(사용자 또는 조직)와 프로젝트 번호(프로젝트 주소의 마지막 숫자)
OWNER="timonPark"
PROJECT_NUMBER="16"

if [[ -z "$OWNER" || -z "$PROJECT_NUMBER" ]]; then
  echo "scripts/project-status.sh 맨 위의 OWNER 와 PROJECT_NUMBER 를 채워야 한다" >&2
  exit 2
fi

status_name() {
  case "$1" in
    todo) echo "Todo" ;;
    in-progress) echo "In Progress" ;;
    done) echo "Done" ;;
    *) echo "상태는 todo, in-progress, done 중 하나다: $1" >&2; exit 2 ;;
  esac
}

field_id() {
  jq -r --arg name "$1" '.fields[] | select(.name == $name) | .id' <<<"$FIELDS"
}

status_option_id() {
  jq -r --arg name "$1" '.fields[] | select(.name == "Status") | .options[] | select(.name == $name) | .id' <<<"$FIELDS"
}

add_issue_to_project() {
  local issue_url
  issue_url="$(gh issue view "$1" --json url --jq .url)"
  gh project item-add "$PROJECT_NUMBER" --owner "$OWNER" --url "$issue_url" --format json --jq .id
}

set_status() {
  gh project item-edit --id "$ITEM_ID" --project-id "$PROJECT_ID" \
    --field-id "$(field_id Status)" --single-select-option-id "$(status_option_id "$1")" >/dev/null
}

set_date() {
  gh project item-edit --id "$ITEM_ID" --project-id "$PROJECT_ID" \
    --field-id "$(field_id "$1")" --date "$2" >/dev/null
}

today() {
  date '+%Y-%m-%d'
}

require_planned_dates() {
  local date_pattern='^[0-9]{4}-[0-9]{2}-[0-9]{2}$'
  if [[ ! "${1:-}" =~ $date_pattern || ! "${2:-}" =~ $date_pattern || "$1" > "$2" ]]; then
    echo "todo 에는 시작일과 마감일을 YYYY-MM-DD 로 주고, 시작일이 마감일보다 늦지 않아야 한다" >&2
    exit 2
  fi
}

date_value() {
  gh api graphql -f id="$ITEM_ID" -f name="$1" --jq '.data.node.fieldValueByName.date // ""' -f query='
    query($id: ID!, $name: String!) { node(id: $id) { ... on ProjectV2Item {
      fieldValueByName(name: $name) { ... on ProjectV2ItemFieldDateValue { date } } } } }'
}

main() {
  local issue_number="$1" status
  status="$(status_name "$2")"
  if [[ "$2" == "todo" ]]; then require_planned_dates "${3:-}" "${4:-}"; fi
  FIELDS="$(gh project field-list "$PROJECT_NUMBER" --owner "$OWNER" --format json)"
  PROJECT_ID="$(gh project view "$PROJECT_NUMBER" --owner "$OWNER" --format json --jq .id)"
  ITEM_ID="$(add_issue_to_project "$issue_number")"
  set_status "$status"
  if [[ "$2" == "todo" ]]; then set_date 시작일 "$3"; set_date 마감일 "$4"; fi
  if [[ "$2" == "in-progress" && -z "$(date_value '실제 시작일')" ]]; then set_date '실제 시작일' "$(today)"; fi
  if [[ "$2" == "done" ]]; then set_date '실제 완료일' "$(today)"; fi
  echo "#$issue_number → $status"
}

if [[ $# -ne 2 && $# -ne 4 ]]; then
  echo "사용: scripts/project-status.sh <이슈 번호> <todo <시작일> <마감일>|in-progress|done>" >&2
  exit 2
fi
main "$@"
