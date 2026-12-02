#include <stdio.h>

#define N 1000

void part1(int *counts) {
  int firstc = 0;
  int firstx = 0;
  int secondc = 0;
  int secondx = 0;
  int thirdc = 0;
  int thirdx = 0;

  for (int x = 0; x < N; x++) {
    int c = counts[x];
    if (c >= firstc) {
      thirdc = secondc;
      thirdx = secondx;

      secondc = firstc;
      secondx = firstx;

      firstc = c;
      firstx = x;
    } else if (c >= secondc) {
      thirdc = secondc;
      thirdx = secondx;

      secondc = c;
      secondx = x;
    } else if (c >= thirdc) {
      thirdc = c;
      thirdx = x;
    }
  }

  printf("Part 1: %d\n", firstx * secondx * thirdx);
}

void part2(int *counts) {
  int firstc = 0;
  int firstx = 0;
  int secondc = 0;
  int secondx = 0;
  int thirdc = 0;
  int thirdx = 0;

  for (int x = 0; x < N; x++) {
    int c = counts[x];
    if (c == 0) {
      continue;
    }

    if (firstc == 0 || c <= firstc) {
      thirdc = secondc;
      thirdx = secondx;

      secondc = firstc;
      secondx = firstx;

      firstc = c;
      firstx = x;
    } else if (secondc == 0 || c <= secondc) {
      thirdc = secondc;
      thirdx = secondx;

      secondc = c;
      secondx = x;
    } else if (thirdc == 0 || c <= thirdc) {
      thirdc = c;
      thirdx = x;
    }
  }

  printf("Part 2: %d\n", firstx * secondx * thirdx);
}

int main() {
  int counts[N] = {};
  int num;
  while (scanf("%d", &num) == 1) {
    counts[num] += 1;
  }

  part1(counts);
  part2(counts);
  return 0;
}
