#!/bin/bash
# Fetch archived flag, GitHub-detected licence, stars, pushed date via the search API (allowed for public repos).
out=reference-repos/_meta/github_meta.tsv; : > $out
grep '^https' reference-repos/_meta/repos.txt | sed 's#https://github.com/##' | while read r; do
  gh api -X GET search/repositories -f q="repo:$r" --jq '.items[0] | [.full_name, .archived, (.license.spdx_id // "none"), .stargazers_count, .pushed_at[:10], .default_branch, (.open_issues_count|tostring)] | @tsv' >> $out 2>/dev/null || echo -e "$r\tERROR" >> $out
  sleep 2.5
done
echo DONE >> $out
