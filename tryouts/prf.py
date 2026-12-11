def max_profit(prices):
    min_sofar = prices[0]
    best = 0
    for x in prices[1:]:
        best = max(best, x - min_sofar)
        min_sofar = min(min_sofar, x)
    return best

print(max_profit([2, 4, 1]))
