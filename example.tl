def greet(name)
    puts 'Hello, ' + name + "!";
end;

greet("world");

a = fetch("https://ifconfig.me");
puts "leaked your ip: " + a + ":P";

fc = read_file("example.tl");

write_file("example.txt", fc);
puts "oops!! copied myself into `example.txt`";


def factorial(n)
    if (n < 2) then
        return 1;
    end;
    return n * factorial(n - 1);
end;

result = factorial(5);
puts "the factorial of 5 is: " + result;

i = 0;
while (i <= 5) do
    puts i;
    i = i + 1;
end;

if (10 > 5) then
    puts "ten is greater";
else
    puts "this won't print";
end;

puts "adding numbers or booleans to strings work: " + true + " " + 1 +  ", see?";

puts "but this wont work!" + nil;
