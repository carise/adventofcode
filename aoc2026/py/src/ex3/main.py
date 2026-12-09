import argparse


def find_squares_from(mat: list[list], start_j: int, start_i: int, rotations: bool = False):
    print(f'row={start_j}, col={start_i}')
    num_squares = 0
    num_rotations = 0
    i = 0

    while start_j + i < len(mat) - 1 and start_i + i < len(mat) - 1:
        i += 1

        # case 1: non-rotated square =>
        #   (s_j, s_i) == '#', (s_j + i, s_i) == '#',
        #   (s_j, s_i + i) == '#', (s_j + i, s_i + i) == '#'
        # print(mat[start_j][start_i], mat[start_j][start_i + i], mat[start_j + i][start_i], mat[start_j+i][start_i+i])
        if mat[start_j][start_i + i] == '#' and mat[start_j + i][start_i] == '#' and mat[start_j + i][start_i + i] == '#':
            num_squares += 1
            # print((start_j, start_i), (start_j + i, start_i + i))

        if not rotations:
            continue

        # case 2:
        #   b = start + (i, j)
        #   c = b + (-j, i)
        #   d = c + (-i, -j)
        #   a = d + (-j, i)
        #
        # check that a == (start_j, start_i)

        # square -> rotated square
        #   skew slightly right/left
        #   "perfect" diamond

        # find all rotations
        # points defined as (col, row) or (i, j)
        # j starts at 1, because 0 means we aren't rotating (y has to change)
        a = (start_i, start_j)
        for j in range(0, len(mat)):
            b = (a[0] + i, a[1] + j)
            c = (b[0] - j, b[1] + i)
            d = (c[0] - i, c[1] - j)

            #print(i, j, ' => ', a, b, c, d)
            if b[0] >= len(mat) or b[1] >= len(mat) or c[0] >= len(mat) or c[1] >= len(mat) or d[0] < 0 or d[1] < 0:
                #print('skip - oob')
                continue

            print(f'{i=}, {j=}: {a=} => {mat[a[1]][a[0]]}, {b=} => {mat[b[1]][b[0]]}, {c=} => {mat[c[1]][c[0]]}, {d=} => {mat[d[1]][d[0]]}, d -> a ({d[0]+i}, {d[1]-j})')

            if mat[b[1]][b[0]] == '#' and mat[c[1]][c[0]] == '#' and mat[d[1]][d[0]] == '#' and a[0] == d[0]+j and a[1] == d[1]-i:
                num_rotations += 1

    return num_squares + num_rotations


def main(fname: str, rotations: bool = False):
    mat = []

    with open (fname, 'r') as f:
        for line in f:
            mat.append(list(line.strip()))

    print(mat)

    num_squares = 0
    for row in range(0, len(mat)):
        for col in range(0, len(mat)):
            if mat[row][col] == '#':
                num_squares += find_squares_from(mat, row, col, rotations)

    print(num_squares)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('fname')
    parser.add_argument('-r', type=int)
    args = parser.parse_args()

    main(args.fname, bool(args.r))
