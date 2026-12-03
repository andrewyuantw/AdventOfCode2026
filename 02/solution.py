from collections import Counter

index_encoding = {c: i for i, c in enumerate("roygbv")}

def find_total_distance(instruction):
    total_distance = 0
    curr_char = 'r'
    for char in instruction:
        curr_char_index = index_encoding[curr_char]
        next_char_index = index_encoding[char]
        if next_char_index <= curr_char_index:
            next_char_index += 6
        total_distance += next_char_index - curr_char_index
        curr_char = char
    return total_distance

def rearrange_instruction(instruction):
    attachment_order = 'rvbgyo'
    letter_frequency_map = Counter(instruction)
    return "".join(c * letter_frequency_map[c] for c in attachment_order)

with open('input.txt') as file:
    instruction = file.read().splitlines()[0]

    ### Part 1
    print(find_total_distance(instruction))

    ### Part 2
    rearrangedInstruction = rearrange_instruction(instruction)
    print(find_total_distance(rearrangedInstruction))


### Tests
assert find_total_distance("obbvb") == 16
assert find_total_distance("roygbv") == 11
assert find_total_distance("vbgyor") == 30
assert find_total_distance("vvvvvv") == 35
assert rearrange_instruction("rybryb") == "rrbbyy"
assert find_total_distance(rearrange_instruction("rybryb")) == 32
assert rearrange_instruction("vrvbvg") == "rvvvbg"
assert find_total_distance(rearrange_instruction("rvvvbg")) == 33
assert find_total_distance(rearrange_instruction("groovyyoyo")) == 55
assert find_total_distance(rearrange_instruction("roygbvroygbvroygbv")) == 103