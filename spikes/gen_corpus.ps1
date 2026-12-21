# Corpus generator (Gate 1): deterministic Java case files + freeze manifest.
$ErrorActionPreference = 'Stop'
$root = (Get-Location).Path
function Write-Case($tier, $name, $code, $features, $outcome) {
  $dir = Join-Path $root "tests\$tier"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $path = Join-Path $dir "$name.java"
  Set-Content -Path $path -Value $code -Encoding ascii
  return @{ path = "tests/$tier/$name.java"; features = $features; outcome = $outcome }
}
function Sub($tpl, $i) { return $tpl.Replace('%I%', [string]$i) }
$cases = @()
for ($i = 1; $i -le 10; $i++) {
  $a = $i * 3; $b = $i + 2
  $tpl = 'public class Basic%I% { public static void main(String[] args) { int x = %A%; int y = %B%; System.out.println(x + y * 2 - x / 3); } }'
  $code = $tpl.Replace('%A%', [string]$a).Replace('%B%', [string]$b).Replace('%I%', [string]$i)
  $cases += Write-Case 'basic' "Basic$i" $code @('L-06') 'translate-clean'
}
for ($i = 11; $i -le 16; $i++) {
  $tpl = 'public class Basic%I% { public static void main(String[] args) { int s = 0; for (int k = 1; k <= %I%; k++) { if (k % 2 == 0) continue; s += k; } while (s < 0) { s++; } do { s--; } while (s > 100); System.out.println(s); } }'
  $cases += Write-Case 'basic' "Basic$i" (Sub $tpl $i) @('L-07') 'translate-clean'
}
for ($i = 17; $i -le 22; $i++) {
  $tpl = 'public class Basic%I% { public static void main(String[] args) { int[] a = new int[]{%I%, 2, 3}; int[][] m = new int[2][2]; m[1][1] = %I%; String t = (a[0] > 2) ? "big" : "small"; System.out.println(a[0] + m[1][1] + t); } }'
  $cases += Write-Case 'basic' "Basic$i" (Sub $tpl $i) @('L-10','L-06') 'translate-clean'
}
for ($i = 23; $i -le 28; $i++) {
  $tpl = 'public class Basic%I% { public static void main(String[] args) { int r = switch (%I%) { case 23, 24 -> 1; case 25 -> { int t = %I% + 1; yield t; } default -> throw new IllegalStateException("x"); }; switch (%I%) { case 23: System.out.println(r); break; default: System.out.println(0); } } }'
  $cases += Write-Case 'basic' "Basic$i" (Sub $tpl $i) @('L-07') 'translate-clean'
}
for ($i = 29; $i -le 34; $i++) {
  $tpl = 'public class Basic%I% { public static void main(String[] args) { try { int y = 10 / (%I% - 29); System.out.println(y); } catch (ArithmeticException e) { System.out.println("div"); } finally { System.out.println("fin"); } int z = %I%; z++; ++z; z *= 2; System.out.println(z); } }'
  $cases += Write-Case 'basic' "Basic$i" (Sub $tpl $i) @('L-08','L-06') 'translate-clean'
}
for ($i = 35; $i -le 40; $i++) {
  $tpl = 'public class Basic%I% { public static void main(String[] args) { Object o = "s"; if (o instanceof String s2) System.out.println(s2.length()); long lv = %I%; double d = lv / 2.0; char c = ''A''; System.out.println((int) d + c); String tb = """%NL%line%I%%NL%"""; System.out.println(tb); } }'
  $cases += Write-Case 'basic' "Basic$i" ((Sub $tpl $i).Replace('%NL%', "`n")) @('L-09','L-06') 'translate-clean'
}
for ($i = 1; $i -le 8; $i++) {
  $tpl = 'class C%I% { int v; C%I%(int v) { this.v = v; } int get() { return v; } void set(int v) { this.v = v; } } public class Classes%I% { public static void main(String[] args) { C%I% c = new C%I%(%I%); c.set(c.get() + 1); System.out.println(c.get()); } }'
  $cases += Write-Case 'classes' "Classes$i" (Sub $tpl $i) @('L-01') 'translate-clean'
}
for ($i = 9; $i -le 16; $i++) {
  $tpl = 'class Base%I% { int v = %I%; int get() { return v; } } class Sub%I% extends Base%I% { int get2() { return super.get() + 1; } } public class Classes%I% { public static void main(String[] args) { Sub%I% s = new Sub%I%(); Base%I% b = s; System.out.println(b.get() + s.get2()); } }'
  $cases += Write-Case 'classes' "Classes$i" (Sub $tpl $i) @('L-03') 'translate-clean'
}
for ($i = 17; $i -le 24; $i++) {
  $tpl = 'interface I%I% { int val(); default int dbl() { return val() * 2; } } class Impl%I% implements I%I% { public int val() { return %I%; } } public class Classes%I% { public static void main(String[] args) { I%I% x = new Impl%I%(); System.out.println(x.dbl()); } }'
  $cases += Write-Case 'classes' "Classes$i" (Sub $tpl $i) @('L-02') 'translate-clean'
}
for ($i = 25; $i -le 32; $i++) {
  $tpl = 'class Box%I%<T> { T v; Box%I%(T v) { this.v = v; } T get() { return v; } } enum E%I% { A, B } public class Classes%I% { public static void main(String[] args) { Box%I%<Integer> b = new Box%I%<Integer>(%I%); Box%I%<String> s = new Box%I%<String>("v%I%"); System.out.println(b.get() + s.get().length() + E%I%.values().length); } }'
  $cases += Write-Case 'classes' "Classes$i" (Sub $tpl $i) @('L-05','L-04') 'translate-clean'
}
for ($i = 33; $i -le 40; $i++) {
  $tpl = 'abstract class A%I% { abstract int f(); final int g() { return f() + 1; } } class B%I% extends A%I% { int f() { return %I%; } static int sm() { return 7; } } public class Classes%I% { static { System.out.println("init"); } public static void main(String[] args) { A%I% a = new B%I%(); System.out.println(a.g() + B%I%.sm()); } }'
  $cases += Write-Case 'classes' "Classes$i" (Sub $tpl $i) @('L-03','L-11') 'translate-clean'
}
for ($i = 1; $i -le 8; $i++) {
  $tpl = 'import java.util.*; public class Coll%I% { public static void main(String[] args) { ArrayList<Integer> a = new ArrayList<>(); a.add(%I%); a.add(2); a.set(0, a.get(0) + 1); System.out.println(a.size() + a.get(1)); System.out.println(a.contains(2)); } }'
  $cases += Write-Case 'collections' "Coll$i" (Sub $tpl $i) @('S-04','S-03') 'translate-clean'
}
for ($i = 9; $i -le 16; $i++) {
  $tpl = 'import java.util.*; public class Coll%I% { public static void main(String[] args) { HashMap<String,Integer> m = new HashMap<>(); m.put("k%I%", %I%); HashSet<String> s = new HashSet<>(); s.add("x"); System.out.println(m.get("k%I%")); System.out.println(s.contains("x") + "" + m.containsKey("k%I%")); } }'
  $cases += Write-Case 'collections' "Coll$i" (Sub $tpl $i) @('S-05','S-03') 'translate-clean'
}
for ($i = 17; $i -le 24; $i++) {
  $tpl = 'public class Coll%I% { public static void main(String[] args) { String s = "Hello%I%"; StringBuilder b = new StringBuilder(s); b.append("!"); System.out.println(b.toString().length() + s.substring(1, 3).length() + s.toUpperCase().length()); } }'
  $cases += Write-Case 'collections' "Coll$i" (Sub $tpl $i) @('S-01') 'translate-clean'
}
for ($i = 25; $i -le 32; $i++) {
  $tpl = 'import java.util.*; public class Coll%I% { public static void main(String[] args) { int[] a = {3, 1, 2}; Arrays.sort(a); List<Integer> l = Arrays.asList(1, 2, 3); Collections.reverse(l); Random r = new Random(42); System.out.println(a[0] + l.get(0) + (r.nextInt(100) >= 0 ? 1 : 0) + Math.max(%I%, 1)); } }'
  $cases += Write-Case 'collections' "Coll$i" (Sub $tpl $i) @('S-06','S-08','S-02') 'translate-clean'
}
for ($i = 33; $i -le 40; $i++) {
  $tpl = 'import java.util.*; public class Coll%I% { public static void main(String[] args) { Optional<String> o = Optional.of("v%I%"); Integer n = Integer.parseInt("4%I%"); System.out.println(o.orElse("d").length() + n + (Boolean.parseBoolean("true") ? 1 : 0) + Objects.requireNonNull("x").length()); } }'
  $cases += Write-Case 'collections' "Coll$i" (Sub $tpl $i) @('S-07','S-02') 'translate-clean'
}
$adv = @(
  @('AdvLambda',   'public class AdvLambda { public static void main(String[] a) { Runnable r = () -> System.out.println(1); r.run(); } }', 'lambda'),
  @('AdvRecord',   'public record AdvRecord(int x) {}', 'record'),
  @('AdvAnon',     'public class AdvAnon { public static void main(String[] a) { Object o = new Object() {}; System.out.println(o); } }', 'anonymous-class'),
  @('AdvInner',    'public class AdvInner { class Inner { int v = 1; } public static void main(String[] a) { System.out.println(new AdvInner().new Inner().v); } }', 'inner-class'),
  @('AdvPattern',  'public class AdvPattern { public static void main(String[] a) { Object o = "x"; int r = switch (o) { case String s -> s.length(); default -> 0; }; System.out.println(r); } }', 'pattern-switch'),
  @('AdvSuperWildcard', 'import java.util.*; public class AdvSuperWildcard { static void f(List<? super Integer> l) {} public static void main(String[] a) { f(new ArrayList<Object>()); } }', 'super-wildcard'),
  @('AdvSync',     'public class AdvSync { public static void main(String[] a) { Object o = new Object(); synchronized (o) { System.out.println(1); } } }', 'synchronized'),
  @('AdvThread',   'public class AdvThread { public static void main(String[] a) throws Exception { Thread t = new Thread(() -> {}); t.start(); t.join(); } }', 'thread'),
  @('AdvReflect',  'public class AdvReflect { public static void main(String[] a) { System.out.println(String.class.getName()); } }', 'reflection'),
  @('AdvSerial',   'import java.io.*; public class AdvSerial implements Serializable { public static void main(String[] a) throws Exception { System.out.println(new AdvSerial()); } }', 'serialization'),
  @('AdvStringBuffer', 'public class AdvStringBuffer { public static void main(String[] a) { StringBuffer b = new StringBuffer("x"); System.out.println(b); } }', 'stringbuffer'),
  @('AdvStream',   'import java.util.stream.*; public class AdvStream { public static void main(String[] a) { System.out.println(Stream.of(1, 2).count()); } }', 'streams'),
  @('AdvFinalize', 'public class AdvFinalize { protected void finalize() {} public static void main(String[] a) { System.out.println(1); } }', 'finalizer')
)
foreach ($c in $adv) { $cases += Write-Case 'advanced' $c[0] $c[1] @($c[2]) 'diagnostic' }
New-Item -ItemType Directory -Force -Path (Join-Path $root 'tests\advanced\adv_jpms') | Out-Null
Set-Content -Path (Join-Path $root 'tests\advanced\adv_jpms\module-info.java') -Value 'module adv.jpms { requires transitive java.base; }' -Encoding ascii
$cases += @{ path = 'tests/advanced/adv_jpms/module-info.java'; features = @('jpms'); outcome = 'diagnostic' }
Set-Content -Path (Join-Path $root 'tests\advanced\AdvBinary.java') -Value 'import com.example.Missing; public class AdvBinary { public static void main(String[] a) { System.out.println(1); } }' -Encoding ascii
$cases += @{ path = 'tests/advanced/AdvBinary.java'; features = @('binary-jar'); outcome = 'diagnostic' }
$manifestCases = @()
foreach ($c in $cases) {
  $full = Join-Path $root ($c.path -replace '/', '\')
  $h = (Get-FileHash -Path $full -Algorithm SHA256).Hash.ToLower()
  $manifestCases += [ordered]@{
    case_id = [IO.Path]::GetFileNameWithoutExtension($c.path)
    path = $c.path
    sha256 = $h
    feature_ids = $c.features
    java_version = '21'
    expected_outcome = $c.outcome
    normalization = $null
    oracle_available = $(if ($c.outcome -eq 'diagnostic') { 'javac-compile-check' } else { 'javac+java' })
    counts_toward = $c.features
  }
}
$manifest = [ordered]@{
  schema = 'jtr-corpus-manifest/1'
  catalog_revision = 'gate0-r4-accepted'
  acceptance_revision = 'gate0-r4-accepted'
  ir_revision = 'gate0-r4-rule10'
  baseline_reference = 'docs/architecture/GATE-0_PROSPECTIVE_BASELINE.md'
  freeze_authority = 'Project Owner (DEC-03)'
  cases = $manifestCases
}
$mpath = Join-Path $root 'tests\corpus-manifest.json'
$manifest | ConvertTo-Json -Depth 6 | Set-Content -Path $mpath -Encoding ascii
$mh = (Get-FileHash -Path $mpath -Algorithm SHA256).Hash.ToLower()
Write-Output "cases=$($manifestCases.Count) manifest_sha256=$mh"
