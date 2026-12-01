/* g++ ../../target/release/libewts.so example.cpp -O2 && ./a.out */

#include "../ewts-cpp.h"
#include <string>
#include <fstream>
#include <iostream>

using namespace std;


string read_sample_ewts_text() {
  string filePath = "sample.txt";

  ifstream file(filePath);

  if (!file.is_open()) {
    cerr << "Failed to open file: " << filePath << endl;

    return "";
  }

  string result;
  string line;
  while (getline(file, line)) {
    result += line + "\n";
  }

  file.close();

  return result;
}



int main()
{
  string src = read_sample_ewts_text();
  EwtsResult * result = ewts_to_unicode(src.c_str());

  printf("Input string is:\n%s\n", src.c_str());
  printf("Converted string is:\n%s", result->text);
  for (size_t i = 0; i < result->warnings_len; i++) {
    const EwtsWarning & w = result->warnings[i];
    printf("Warning %d at byte %zu: %.*s\n", (int)w.kind, w.pos, (int)w.len, src.c_str() + w.pos);
  }
  free_ewts_result(result);

  EwtsResult * back = unicode_to_ewts("བཀྲ་ཤིས་");
  printf("Back to EWTS: %s\n", back->text);
  free_ewts_result(back);
}

