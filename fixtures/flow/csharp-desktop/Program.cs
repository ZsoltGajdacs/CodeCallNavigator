namespace DesktopFlow;

public static class Program
{
    public static void Main() => System.Console.WriteLine(Decision.Compute(2));
}

public static class Decision
{
    public static int Compute(int value) => value * 2;
}
