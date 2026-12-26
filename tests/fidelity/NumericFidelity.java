public class NumericFidelity {
    public static void main(String[] args) {
        int min = Integer.MIN_VALUE;
        System.out.println(min / -1);          // overflow wraps
        System.out.println(min % -1);          // 0
        System.out.println(1 << 33);           // shift distance masked
        System.out.println(1L << 65);
        System.out.println(-8 >> 2);
        System.out.println(-8 >>> 2);
        System.out.println(Integer.MAX_VALUE + 1); // wraps
        System.out.println(1000000 * 1000000);
        double nan = 0.0 / 0.0;
        System.out.println((int) nan);         // 0
        System.out.println((int) 3.9e10);      // saturates to MAX_VALUE
        System.out.println((int) -3.9e10);     // saturates to MIN_VALUE
        char c = 'A';
        System.out.println(c + 1);             // 66 (char promotion)
        System.out.println((char) (c + 2));    // C
        byte b = 100;
        b += 100;                              // compound: wraps via cast
        System.out.println(b);                 // -56
        short s = 30000;
        s += 10000;
        System.out.println(s);                 // -25536
        int x = 5;
        x *= 3.5;                              // compound float promotion then cast
        System.out.println(x);                 // 17
        long lv = 9223372036854775807L;
        System.out.println(lv + 1);            // wraps to MIN
        System.out.println(Math.abs(Integer.MIN_VALUE)); // MIN (wrapping abs)
        double d = 7.0 / 2;
        System.out.println(d);
        float f = 1.5f;
        System.out.println(f + 1);
    }
}
