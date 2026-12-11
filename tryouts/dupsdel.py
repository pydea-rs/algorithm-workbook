def remove_duplicates(nums):
    current = 0
    if not nums: return 0
    for i in range(1, len(nums)):
        if nums[i-1] == nums[i]:
            continue
        current += 1
        nums[current] = nums[i]
    return current+1

remove_duplicates([1,1,2])
