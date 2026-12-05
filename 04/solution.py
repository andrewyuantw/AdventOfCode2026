from collections import defaultdict

def is_valid(letter_index_map, curr_guess):
    curr_guess_slots = {}
    for key in letter_index_map:
        for value in letter_index_map[key]:
            transformed_value = value % curr_guess
            if transformed_value in curr_guess_slots and curr_guess_slots[transformed_value] != key:
                return False
            curr_guess_slots[transformed_value] = key
    return True

def find_min_instructions(instruction):
    letter_index_map = defaultdict(list)
    for i, c in enumerate(instruction):
        if c != "?":
            letter_index_map[c].append(i)
    curr_guess = max(1, len(letter_index_map.keys()))
    
    while True:
        if is_valid(letter_index_map, curr_guess):
            return curr_guess
        curr_guess += 1


with open('input.txt') as file:
    instructions = file.read().splitlines()

### Part 1
print(sum(find_min_instructions(instruction) for instruction in instructions))

### Part 2
print(find_min_instructions("".join(instructions)))

### Tests
assert(find_min_instructions("o??v???y") == 5)
assert(find_min_instructions("??bg?v??") == 4)
assert(find_min_instructions("??b?????") == 1)
assert(find_min_instructions("???") == 1)