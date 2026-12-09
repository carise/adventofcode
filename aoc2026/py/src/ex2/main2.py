from collections import Counter

colormap = {
        'r': 1,
        'o': 2,
        'y': 3,
        'g': 4,
        'b': 5,
        'v': 6,
}

# roygbvroygbvroygbv
# rrrvvvbbbgggyyyooo
# 6 12 18 23 29 35 40 46...

# rybryb
# rrbbyy

ctr = Counter()

def main():
    dist = 0
    prev_pos = 1

    with open('input.txt', 'r') as f:
        while (True):
            step = f.read(1).strip()
            if not step:
                break
            ctr[step] += 1

    print(ctr)

    for step in ['r', 'v', 'b', 'g', 'y', 'o']:
        for s in range(0, ctr[step]):
            pos = colormap[step]
            if pos == prev_pos:
                diff = 6
            elif pos > prev_pos:
                diff = pos - prev_pos
            else:
                diff = pos + 6 - prev_pos
            dist += diff
            print(step, dist, diff)
            prev_pos = pos

    print(dist)


if __name__ == '__main__':
    main()

