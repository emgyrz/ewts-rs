// Speed of the BDRC Java converter: java -classpath ... java_bench.java <EWTS file> <Unicode file>

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.Arrays;
import java.util.function.UnaryOperator;

import io.bdrc.ewtsconverter.EwtsConverter;

public class java_bench {

  // The same in all the benchmarks: untimed warm-up runs for at least 3 s (the JIT compilers need it), then timed
  // runs.
  private static final int WARMUP = 5;
  private static final double WARMUP_SECONDS = 3.0;
  private static final int RUNS = 30;

  public static void main(final String[] args) throws Exception {
    final String ewts = Files.readString(Paths.get(args[0]));
    final String unicode = Files.readString(Paths.get(args[1]));
    final EwtsConverter converter = new EwtsConverter();

    measure("etu", ewts, converter::toUnicode);
    measure("ute", unicode, converter::toWylie);
  }

  // Prints "name, direction, median MB/s, best MB/s", tab-separated.
  private static void measure(final String direction, final String src, final UnaryOperator<String> convert) {
    String sink = "";
    final long warmup = System.nanoTime();
    for (int i = 0; i < WARMUP || (System.nanoTime() - warmup) / 1e9 < WARMUP_SECONDS; i++) {
      sink = convert.apply(src);
    }
    final double[] times = new double[RUNS];
    for (int i = 0; i < RUNS; i++) {
      final long start = System.nanoTime();
      sink = convert.apply(src);
      times[i] = (System.nanoTime() - start) / 1e9;
    }
    Arrays.sort(times);
    final double mb = src.getBytes(StandardCharsets.UTF_8).length / 1e6;
    // Keeps the results from being optimized away.
    if (sink.isEmpty()) {
      System.err.println("empty result");
    }
    System.out.println(String.format(java.util.Locale.ROOT, "ewts-converter (Java)\t%s\t%.2f\t%.2f",
        direction, mb / times[RUNS / 2], mb / times[0]));
  }
}
