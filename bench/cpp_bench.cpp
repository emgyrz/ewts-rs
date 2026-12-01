// Speed of ewts-rs through the C bindings: cpp_bench <EWTS file> <Unicode file>

#include "../ewts-c/ewts-cpp.h"
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>

using namespace std;

// The same in all the benchmarks: untimed warm-up runs for at least 3 s (the JIT compilers need it), then timed runs.
const int WARMUP = 5;
const double WARMUP_SECONDS = 3.0;
const int RUNS = 30;

string read_file(const char *path) {
  ifstream file(path, ios::binary);
  stringstream ss;
  ss << file.rdbuf();
  return ss.str();
}

// Prints "name, direction, median MB/s, best MB/s", tab-separated. Freeing the result is timed too.
void measure(const char *direction, const string &src, EwtsResult *(*convert)(const char *)) {
  auto warmup = chrono::steady_clock::now();
  for (int i = 0; i < WARMUP || chrono::duration<double>(chrono::steady_clock::now() - warmup).count() < WARMUP_SECONDS;
       i++) {
    free_ewts_result(convert(src.c_str()));
  }
  vector<double> times;
  for (int i = 0; i < RUNS; i++) {
    auto start = chrono::steady_clock::now();
    free_ewts_result(convert(src.c_str()));
    times.push_back(chrono::duration<double>(chrono::steady_clock::now() - start).count());
  }
  sort(times.begin(), times.end());
  double mb = src.size() / 1e6;
  printf("ewts-rs (C++)\t%s\t%.2f\t%.2f\n", direction, mb / times[RUNS / 2], mb / times[0]);
}

int main(int argc, char **argv) {
  if (argc < 3) {
    fprintf(stderr, "usage: %s <EWTS file> <Unicode file>\n", argv[0]);
    return 1;
  }
  measure("etu", read_file(argv[1]), ewts_to_unicode);
  measure("ute", read_file(argv[2]), unicode_to_ewts);
  return 0;
}
