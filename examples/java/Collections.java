import java.util.*;

public class Collections {
    public static void main(String[] args) {
        ArrayList<String> names = new ArrayList<>();
        names.add("ada");
        names.add("grace");
        HashMap<String, Integer> ages = new HashMap<>();
        ages.put("ada", 36);
        System.out.println(names.size());
        System.out.println(names.get(1));
        System.out.println(ages.get("ada"));
    }
}
