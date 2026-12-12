## Twenty-three people

Imagine a room of 23 people. The chance that at least two of them share a birthday is just over 50%, assuming each of the 365 days is equally likely and birthdays are independent. People often imagine trying to match their own birthday. The room gives you 253 different pairs to try.

In the summer of 2023, David Lorenzini, Leonard Hintz and I worked on the problem in the computer architecture lab at the Technical University of Munich. Our assignment asked the question in reverse. For a given probability and number of possible days, how large should the group be?

## Count the ways everyone differs

The first person can have any birthday. The second has a 364 in 365 chance of avoiding it. If those two birthdays differ, the third has 363 days left to choose from. Multiply those probabilities together and you get the probability that every birthday is different.

Subtract the result from one. That gives the probability of at least one match.

<!-- demo:birthday -->

The exact calculation is easy to run for a small group. In a larger problem, the interesting part is whether we can get close enough without calculating a product whose length depends on the answer we’re looking for.

## Where the square root comes from

For a small positive value of *x*, we can approximate 1 − *x* with exp(−*x*). That turns the product into an exponential of a sum. The integers from zero through *k* − 1 add up to *k* × (*k* − 1) / 2. For *d* possible days, the probability of a shared birthday is approximately

<div class="formula" aria-label="One minus the exponential of negative k times k minus one divided by two d">1 − exp(−k(k − 1) / (2d))</div>

Now we can turn it around. Take the natural logarithm of the probability of no match and solve a quadratic equation for the group size. That leaves us with two operations worth studying in detail, a logarithm and a square root.

## Fast in isolation

We tried several approaches, including polynomial approximations, lookup tables and Newton iterations. We compared them with the standard library and measured the final birthday calculation as well as the individual functions.

On our test machine, the Remez approximations had the lowest run times for the individual logarithm and square root tests. Some of the alternatives traded extra work for better accuracy. The standard library could also take advantage of the processor’s square root instruction.

The most useful result was that a quick approximation could still be a bad choice for the complete problem. A tiny change in probability near a threshold can move the group size by a whole person. That’s especially awkward when the thing you promised to return is the *smallest* group that meets the threshold.

It was a computer architecture exercise, but it’s also a good example of how I like learning mathematics. I had a reason to care about the error in a logarithm. It could change the answer someone would actually use.
