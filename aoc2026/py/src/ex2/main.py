

colormap = {
        'r': 1,
        'o': 2,
        'y': 3,
        'g': 4,
        'b': 5,
        'v': 6,
}


def main():
    dist = 0
    prev_pos = 1
    prev_diff = 0

    with open('input.txt', 'r') as f:
        while (True):
            step = f.read(1).strip()
            if not step:
                break
            pos = colormap[step]
            if dist == 0 or pos > prev_pos:
                diff = pos - prev_pos
            if pos < prev_pos:
                diff = 6 - prev_pos + pos
            if pos == prev_pos:
                diff = 6
            dist = dist + diff
            print(dist, prev_diff, pos)
            prev_pos = pos
    print(dist)


if __name__ == '__main__':
    main()

