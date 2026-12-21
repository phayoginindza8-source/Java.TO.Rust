public class FlowControl {
    static int classify(int n) {
        return switch (n) {
            case 0 -> 100;
            case 1, 2 -> 200;
            default -> 300;
        };
    }

    public static void main(String[] args) {
        int sum = 0;
        for (int i = 0; i < 5; i++) {
            sum += i * i;
        }
        System.out.println(sum);
        System.out.println(classify(2));
        try {
            int boom = 10 / (3 - 3);
            System.out.println(boom);
        } catch (ArithmeticException e) {
            System.out.println("caught");
        }
    }
}
