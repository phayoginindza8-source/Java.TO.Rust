import java.util.*; public class AdvSuperWildcard { static void f(List<? super Integer> l) {} public static void main(String[] a) { f(new ArrayList<Object>()); } }
