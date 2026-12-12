using System;
using System.Collections.Generic;
using System.Linq;

namespace callofdutywarzonesettings;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "8fqn-15e05e";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// c9ra-f914
