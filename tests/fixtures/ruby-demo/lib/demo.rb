# A small calculator.
class Calc
  # Add two numbers.
  def add(a, b)
    a + b
  end

  def total
    add(1, 2)
  end
end

puts Calc.new.total
