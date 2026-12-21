public class AdvThread { public static void main(String[] a) throws Exception { Thread t = new Thread(() -> {}); t.start(); t.join(); } }
