from collections import deque

with open('input.txt') as file:
    buttons = [token[1:-1] for token in file.read().splitlines()[0].split(" ")]

def generate_possible_new_values(num, cap):
    possible_values = set()
    for button in buttons:
        if 'bksp' in button:
            new_value = num // 10
        elif 'oct' in button:
            new_value = int(oct(num)[2:])
        elif '->' in button:
            a, b = button.split("->")
            new_value = int(str(num).replace(a, b))
        elif '/' in button:
            _, a = button.split("/")
            new_value = int(num / int(a))
        elif '*' in button:
            _, a = button.split("*")
            new_value = num * int(a)
        else:
            a = button
            new_value = 10 * num + int(a)
        if new_value <= cap:
            possible_values.add(new_value)
    return possible_values

# Part 1: At most three button presses
bfs = deque([(0, 0)])
visited = {0}
while bfs:
    curr, num_buttons_pressed = bfs.popleft()
    new_values = generate_possible_new_values(curr, float('inf'))
    for value in new_values:
        if value not in visited:
            visited.add(value)
            if num_buttons_pressed <= 1:
                bfs.append((value, num_buttons_pressed + 1))
print(sum(visited))

# Part 2: Only limit is 4 digit display
bfs = deque([0])
visited = {0}
while bfs:
    curr = bfs.popleft()
    new_values = generate_possible_new_values(curr, 9999)
    for value in new_values:
        if value not in visited:
            visited.add(value)
            bfs.append(value)
print(sum(visited))

    