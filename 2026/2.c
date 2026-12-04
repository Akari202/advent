#include <stdint.h>
#include <stdio.h>
#include <sys/param.h>
#include <unistd.h>

int get_char_idx(char input) {
  switch (input) {
  case 'r':
    return 0;
  case 'o':
    return 1;
  case 'y':
    return 2;
  case 'g':
    return 3;
  case 'b':
    return 4;
  case 'v':
    return 5;
  default:
    printf("Unknown waypoint");
    return -1;
  }
}

int distance_to(int current, int next) {
  int distance = next > current ? next - current : 6 + next - current;
  char positions[] = {'r', 'o', 'y', 'g', 'b', 'v'};
  // printf("From: %c\tTo: %c\tDist: %i\n", positions[current], positions[next],
  //        distance);
  return distance;
}

void part_one() {
  char current = 'r';
  char buf[1];
  int traveled = 0;

  while (read(0, buf, sizeof(buf)) > 0 && *buf > 97) {
    int waypoint_index = get_char_idx(*buf);
    int current_index = get_char_idx(current);
    current = *buf;
    traveled += distance_to(current_index, waypoint_index);
    // traveled += waypoint_index <= current_index
    //                 ? 6 - current_index + waypoint_index
    //                 : waypoint_index - current_index;

    // printf("%c\t%i\t%i\t%i\n", *buf, current_index, waypoint_index,
    // traveled);
  }

  printf("%i", traveled);
}

void part_two() {
  int counts[] = {0, 0, 0, 0, 0, 0};
  char buf[1];
  while (read(0, buf, sizeof(buf)) > 0 && *buf > 97) {
    int index = get_char_idx(*buf);
    counts[index]++;
  }

  int total = 0;
  int current = 0;
  for (int i = 0; i < 6; i++) {
    int index = i > 0 ? 6 - i : i;
    int count = counts[index];
    // printf("cnt: %i, idx: %i, cur: %i, i: %i, total: %i\n", count, index,
    //        current, i, total);
    if (count > 0) {
      total += (count - 1) * 6 + distance_to(current, index);
      current = index;
    }
  }

  // Im just really bad at reading the problem smh
  // int direction = 1;
  // int i = 0;
  // int j = 5;
  // while (i <= j) {
  //   int index = direction > 0 ? i : j;
  //   direction > 0 ? i++ : j--;
  //   int distance = distance_to(current, index);
  //   printf("ct: %i, idx: %i, cur: %i, ijd: %i,%i,%i, total: %i, dst: %i\n",
  //          count, index, current, i, j, direction, total, distance);
  //   if (count > 0) {
  //     total += (count - 1) * 6 + distance;
  //     direction *= -1;
  //     current = index;
  //   }
  // }

  printf("%i", total);
}

int main(int argc, char *argv[]) {
  switch (*argv[1]) {
  case '1':
    part_one();
    break;
  case '2':
    part_two();
    break;
  }
}
