// The README's code examples, run as tests so that the README cannot drift from the code.
// Generated from the same snippets as the README.
using System.Linq;
using Xunit;

namespace PublicProjects.Tests;

public class LiechtensteinPassportNumberReadmeTests
{
    /// <summary>README: 1. Validate what the user typed</summary>
    [Fact]
    public void Tutorial1()
    {
        var typed = "R00536";
        if (LiechtensteinPassportNumber.Validate(typed) is null)
        {
            // Accept the value.
        }
        Assert.True(LiechtensteinPassportNumber.IsValid(typed));
    }

    /// <summary>README: 2. Tell the user what is wrong</summary>
    [Fact]
    public void Tutorial2()
    {
        static string Message(LiechtensteinPassportNumberError error) => error switch
        {
                LiechtensteinPassportNumberError.Characters => "This number contains characters that are not allowed.",
                LiechtensteinPassportNumberError.Length => "This number has the wrong number of characters.",
                LiechtensteinPassportNumberError.Checksum => "This number looks mistyped: its check digit does not match.",
                LiechtensteinPassportNumberError.Date => "The date of birth in this number is not a real date.",
                LiechtensteinPassportNumberError.Structure => "This number does not follow the issuing rules.",
            _ => "This number is not valid.",
        };

        var error = LiechtensteinPassportNumber.Validate("\u00a700536");
        Assert.Equal("This number contains characters that are not allowed.", error is { } e ? Message(e) : "");
    }

    /// <summary>README: 3. Keep the validated value</summary>
    [Fact]
    public void Tutorial3()
    {
        static string Record(LiechtensteinPassportNumber id) => $"stored {id.Value.Length} characters";

        var id = LiechtensteinPassportNumber.Parse("R00536");
        Assert.Equal("R00536", id.Value);
        Assert.Equal("stored 6 characters", Record(id));
    }

    /// <summary>README: 4. Normalize before storing</summary>
    [Fact]
    public void Tutorial4()
    {
        Assert.Equal("R00536", LiechtensteinPassportNumber.Compact("R00536"));
    }

    /// <summary>README: 5. Check many values at once</summary>
    [Fact]
    public void Tutorial5()
    {
        string[] inputs = ["R00536", "\u00a700536", ""];
        var accepted = inputs.Where(LiechtensteinPassportNumber.IsValid).ToArray();
        Assert.Equal(new[] { "R00536" }, accepted);

        var problems = inputs.Select(LiechtensteinPassportNumber.Validate).Where(error => error is not null).ToArray();
        Assert.Equal(2, problems.Length);
    }

    /// <summary>README: 6. Catch an invalid value</summary>
    [Fact]
    public void Tutorial6()
    {
        var thrown = Assert.Throws<LiechtensteinPassportNumberException>(() => LiechtensteinPassportNumber.Parse("\u00a700536"));
        Assert.Equal(LiechtensteinPassportNumberError.Characters, thrown.Error);
        Assert.False(LiechtensteinPassportNumber.TryParse("\u00a700536", out _));
    }
}
