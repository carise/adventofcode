from collections import Counter

num_ctr = Counter()


def main():
    with open('input.txt', 'r') as f:
        for line in f:
            num = int(line.strip())
            num_ctr[num] += 1

    nums = num_ctr.most_common()
    print(nums[0][0] * nums[1][0] * nums[2][0])

    print(nums[-1][0] * nums[-2][0] * nums[-3][0])

if __name__ == '__main__':
    main()
