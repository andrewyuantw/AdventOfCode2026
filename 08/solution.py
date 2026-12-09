SEED = "mjncshkq"
START_1 = 1405
LENGTH = 16

PART_2_BUFFER = 100000000000000
START_2 = START_1 + PART_2_BUFFER

def get_index_given_n(n):
    return (n * (n + 1)) / 2 + len(SEED)

# Here, I am doing len(seed) + (n * (n + 1) / 2)
def find_lowest_n_value_before_index(index):
    x = index - len(SEED)
    starting_guess = int((2 * x) ** 0.5) + 1
    while get_index_given_n(starting_guess) > index:
        starting_guess -= 1
    return starting_guess

def find_characters_at_password_index(index):
    if index < len(SEED):
        return SEED[index]
    n = find_lowest_n_value_before_index(index)
    n_ending_index = get_index_given_n(n + 1) - 1
    num_back_from_ending_index = int(n_ending_index - index)
    return find_characters_at_password_index(n + num_back_from_ending_index)


print("".join([find_characters_at_password_index(i) for i in range(START_1 - 1, START_1 + LENGTH - 1)]))
print("".join([find_characters_at_password_index(i) for i in range(START_2 - 1, START_2 + LENGTH - 1)]))