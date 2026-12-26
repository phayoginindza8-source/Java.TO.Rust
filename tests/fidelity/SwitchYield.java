public class SwitchYield {
    static int viaTry(int n) {
        return switch (n) {
            case 0 -> {
                try {
                    yield 10;
                } finally {
                    System.out.println("fin-try");
                }
            }
            case 1 -> {
                try {
                    yield 20;
                } finally {
                    yield 99; // finally-yield overrides try-yield
                }
            }
            default -> 30;
        };
    }

    public static void main(String[] args) {
        System.out.println(viaTry(0));
        System.out.println(viaTry(1));
        System.out.println(viaTry(2));
        int r = switch (5) {
            case 5 -> {
                int inner = switch (5) {
                    case 5 -> { yield 55; }
                    default -> { yield 0; }
                };
                yield inner;
            }
            default -> 0;
        };
        System.out.println(r);
        for (int i = 0; i < 3; i++) {
            int q = switch (i) {
                case 0 -> {
                    try { yield 100; } finally { System.out.println("loop-fin"); }
                }
                default -> 200;
            };
            System.out.println(q);
        }
    }
}
