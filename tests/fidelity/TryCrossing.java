public class TryCrossing {
    static int find(int[] a, int target) {
        for (int i = 0; i < a.length; i++) {
            try {
                if (a[i] == target) return i;
                int dummy = 10 / (i + 1);
                System.out.println(dummy);
            } catch (ArithmeticException e) {
                return -99;
            }
        }
        return -1;
    }

    static int loopBreak() {
        int s = 0;
        outer:
        for (int i = 0; i < 10; i++) {
            try {
                if (i == 3) break outer;
                s += i;
            } catch (RuntimeException e) {
                s += 100;
            }
        }
        return s;
    }

    public static void main(String[] args) {
        int[] a = {5, 7, 9};
        System.out.println(find(a, 7));   // 1 (return crosses try)
        System.out.println(find(a, 4));   // -1
        System.out.println(loopBreak());  // 0+1+2 = 3 (break crosses try)
        try {
            int y = 10 / (2 - 2);
            System.out.println(y);
        } catch (ArithmeticException e) {
            System.out.println("div");
        } finally {
            System.out.println("fin");
        }
    }
}
