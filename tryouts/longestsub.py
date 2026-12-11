def length_of_longest_substring(s: str):
    if not s:
        return 0
    seen = {}
    longest = 0
    left = 0
    seen[s[0]] = 0
    for r in range(1, len(s)):
        if s[r] in seen:
            longest = max(longest, r - left)
            left = seen[s[r]] + 1
        seen[s[r]] = r
    longest = max(longest, len(s) - left)
    return longest

print(length_of_longest_substring("abcabcbb"))
