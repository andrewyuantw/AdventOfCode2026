from collections import Counter
with open('input.txt') as file:
    lines = file.read().splitlines()
    commonKeysOrdered = [int(k) for k, _ in Counter(lines).most_common()]
    print(commonKeysOrdered[0] * commonKeysOrdered[1] * commonKeysOrdered[2])