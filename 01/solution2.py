from collections import Counter
with open('input.txt') as file:
    lines = file.read().splitlines()
    commonKeysOrderedReversed = [int(k) for k, _ in Counter(lines).most_common()][::-1]
    print(commonKeysOrderedReversed[0] * commonKeysOrderedReversed[1] * commonKeysOrderedReversed[2])