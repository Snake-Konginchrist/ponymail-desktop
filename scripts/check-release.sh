#!/usr/bin/env bash
# 公开标签不可移动。草稿和构建必须对应同一提交，查询失败时也不能覆盖附件。
set -euo pipefail
tag="v$(jq -er '.version' src-tauri/tauri.conf.json)"
repo="repos/${GH_REPO:?}"
sha="${GITHUB_SHA:?}"
refs=$(gh api "$repo/git/matching-refs/tags/$tag")
if jq -e --arg ref "refs/tags/$tag" 'any(.[]; .ref == $ref)' <<< "$refs" >/dev/null; then
  actual=$(gh api "$repo/commits/$tag" --jq .sha)
  if [[ "$actual" != "$sha" ]]; then
    echo "::error::$tag 指向 $actual，构建来自 $sha。请增加版本号，不要移动已有标签。" >&2
    exit 1
  fi
fi
releases=$(gh api --paginate --slurp "$repo/releases?per_page=100")
draft=$(jq -cer --arg tag "$tag" '[.[][]|select(.tag_name==$tag)] | if length>1 then error("重复发布") else .[0] // {} end' <<< "$releases")
if [[ "$draft" != '{}' ]]; then
  jq -e --arg sha "$sha" '.draft and .target_commitish==$sha and (.assets|length)==0' <<< "$draft" >/dev/null || {
    echo "::error::已有发布或非空草稿，停止以免混用不同构建。" >&2
    exit 1
  }
  echo existing
else
  echo new
fi
