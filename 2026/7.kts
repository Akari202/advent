import kotlin.math.abs

fun Int.gcd(other: Int): Int {
    var a = abs(this)
    var b = abs(other)

    while (b != 0) {
        val remainder = a % b
        a = b
        b = remainder
    }
    return a
}

// https://www.reddit.com/r/adventofcode/s/XQgrXTW4M6
fun gaussianElimination(a: List<Array<Int>>): List<Long> {
    // Forward elimination, processing columns from left to right.
    // This will leave a matrix in row echelon form.
    // In row echelon form the diagonal is non-zero and everything below/left is zeroes
    for (pivot in a.indices) {
        // Make leading coefficient of each row positive to make subsequent calculations easier.
        for (row in a.drop(pivot)) {
            if (row[pivot] < 0) {
                // Flip signs of each coefficient.
                for (j in row.indices) {
                    row[j] = -row[j]
                }
            }
        }

        while (true) {
            // Reduce by GCD each time to work with as small numbers as possible.
            for (row in a.drop(pivot)) {
                var factor = 0
                for (next in row.drop(pivot)) {
                    if (next != 0) {
                        factor =
                            if (factor == 0) {
                                abs(next)
                            } else {
                                factor.gcd(abs(next))
                            }
                    }
                }
                if (factor > 1) {
                    for (j in row.indices.drop(pivot)) {
                        row[j] /= factor // Dividing by gcd is an integer safe division
                    }
                }
            }

            val column = a.map { row -> row[pivot] }

            // If only one non-zero coefficient remaining in the column then we're done.
            if (column.drop(pivot).count { it > 0 } == 1) {
                // Move this row into the pivot location if not already there
                val index = column.indexOfLast { it > 0 }

                if (index != pivot) {
                    for (col in a[0].indices) { // Swap row 'index' and 'pivot'
                        val temp = a[pivot][col]
                        a[pivot][col] = a[index][col]
                        a[index][col] = temp
                    }
                }
                break
            }

            // Find the row with the lowest non-zero leading coefficient.
            val min = column.drop(pivot).filter { it > 0 }.min()
            val index = column.indexOfLast { it == min }

            // Subtract as many multiples of this minimum row from each other row as possible
            // to shrink the coefficients of our column towards zero.
            for (row in pivot..<a.size) {
                if (row != index && column[row] != 0) {
                    // "factor" is the largest integer multiple we can use without going over min,
                    // so integer division is desired here.
                    val factor = column[row] / min
                    for (col in pivot..<a[row].size) {
                        a[row][col] -= factor * a[index][col]
                    }
                }
            }
        }
    }

    // Back substitution, processing columns from right to left. This will leave the matrix in
    // reduced row echelon form with the solved unknowns in the last column.
    for (pivot in (a.indices).reversed()) {
        if (a[pivot][a.size].mod(a[pivot][pivot]) != 0) {
            // Only integer solutions are supported, if decimal solutions are required
            // the above division needs to be done with a non-integer datatype.
            error("Gaussian elimination results in a non-integer division which is not supported")
        }
        // Only the pivot and the result are non-zero. Divide both by the pivot to get the pivot to 1.
        a[pivot][a.size] /= a[pivot][pivot]
        a[pivot][pivot] = 1

        // Zero out everything in the column above the pivot
        for (row in 0..<pivot) {
            // . . . | .
            // 0 1 x | .  <== "row"-row
            // 0 0 1 | .  <== "pivot"-row
            // Multiply pivot-row with 'x' then subtract that from row-row to zero out 'x'
            // Since all but pivot and result is 0 those are the one two that gets updated.
            a[row][a.size] -= a[pivot][a.size] * a[row][pivot]
            a[row][pivot] = 0
        }
    }

    return a.map { it.last().toLong() }
}

var lines = ArrayList<String>()
do {
    val input = readlnOrNull()
} while (input != null && lines.add(input))

fun partOne() {
    var locations = HashMap<String, List<Int>>()

    fun matchInstruction(instr: String): Boolean {
        val split = instr.split(" ", limit = 2)
        if ("is at" in split[1]) {
            if (locations.containsKey(split[0])) {
                return false
            }
            val coords =
                split[1].slice(6..<split[1].length).split(",").map { it.toInt() }
            locations[split[0]] = coords
        } else if ("is between" in split[1]) {
            val parentnames = split[1].slice(11..<split[1].length).split(" and ")
            val parents = parentnames.map { locations.get(it) }
            if (parents[0] != null && parents[1] != null && !locations.containsKey(split[0])) {
                locations[split[0]] = List(2) { (parents[0]!![it] + parents[1]!![it]) / 2 }
            } else if (parents[0] == null && parents[1] != null && locations.containsKey(split[0])) {
                val me = locations[split[0]]!!
                locations[parentnames[0]] = List(2) { me[it] + me[it] - parents[1]!![it] }
            } else if (parents[0] != null && parents[1] == null && locations.containsKey(split[0])) {
                val me = locations[split[0]]!!
                locations[parentnames[1]] = List(2) { me[it] + me[it] - parents[0]!![it] }
            } else {
                // println(instr)
                return false
            }
        } else {
            val parts = split[1].slice(3..<split[1].length).split(" from ")
            val coords = parts[0].split(",").map { it.toInt() }
            if (locations.containsKey(parts[1]) && !locations.containsKey(split[0])) {
                val parent = locations.getValue(parts[1])
                locations[split[0]] = List(2) { parent[it] + coords[it] }
            } else if (!locations.containsKey(parts[1]) && locations.containsKey(split[0])) {
                val parent = locations.getValue(split[0])
                locations[parts[1]] = List(2) { parent[it] - coords[it] }
            } else {
                // println(instr)
                return false
            }
        }
        return true
    }

    var changed: Boolean
    do {
        changed = false
        for (i in lines) {
            changed = changed || matchInstruction(i)
        }
    } while (changed)
    println(locations["SHOVEL"])
// println(locations)
// println(locations["SHOVEL"])
// println(locations["X"])
// println(locations["QP"])
// println(locations["SCD"])
// println(locations["TFDGSW"])
// println(locations["JVCWK"])
// println(locations["NVFK"])
// println(locations["RD"])
// println(locations["SCD"])
// println(locations["KPW"])
// println(locations["NDDJKJ"])
// println(locations["FCRQDD"])
// println(locations["PP"])
// println(locations["ND"])
}

// Give each named location P
// P two unknowns: xP
// xP​ and yP
// yP​. Every instruction becomes a linear equation in those variables.
//
//     Fixed location: “PP is at a,ba,b”
//     xP=a,yP=bxP​=a,yP​=b
//
//     Offset from another location: “PP is dx,dydx​,dy​ from QQ”
//     xP−xQ=dx,yP−yQ=dyxP​−xQ​=dx​,yP​−yQ​=dy​
//
//     Halfway between two locations: “PP is between QQ and RR”
//     2xP−xQ−xR=0,2yP−yQ−yR=02xP​−xQ​−xR​=0,2yP​−yQ​−yR​=0

fun partTwo() {
    var locations: MutableList<String> = mutableListOf()
    
    for (i in lines) {
        val split = i.split(" ", limit = 2)
        locations.add(split[0])
        if ("from" in split[1]) {
        locations.add(split[1].slice(3..<split[1].length).split(" from ")[1])
        } else if ("is between" in split[1]) {
            for (j in split[1].slice(11..<split[1].length).split(" and ")) {
        locations.add(j)
            }
        } 

    }

    val cols = locations.size * 2 + 1
    var matrix: MutableList<Array<Int>> = mutableListOf()

    fun matchInstruction(instr: String) {
        val split = instr.split(" ", limit = 2)
            val index = locations.indexOf(split[0])
        if ("is at" in split[1]) {
            val coords = split[1].slice(6..<split[1].length).split(",").map { it.toInt() }
        var row_x = Array<Int>(cols + 1) {0}
        row_x[index] = 1
        row_x[cols] = coords[0]
        matrix.add(row_x)
        var row_y = Array<Int>(cols + 1) {0}
        row_y[index * 2] = 1
        row_y[cols] = coords[1]
        matrix.add(row_y)
        } else if ("is between" in split[1]) {
            val parents = split[1].slice(11..<split[1].length).split(" and ").map { locations.indexOf(it) }
        var row_x = Array<Int>(cols + 1) {0}
        row_x[index] = 2
        row_x[parents[0]] = -1
        row_x[parents[1]] = -1
        matrix.add(row_x)
        var row_y = Array<Int>(cols + 1) {0}
        row_y[index * 2] = 2
        row_y[parents[0] * 2] = -1
        row_y[parents[1] * 2] = -1
        matrix.add(row_y)
        } else {
            val parts = split[1].slice(3..<split[1].length).split(" from ")
            val coords = parts[0].split(",").map { it.toInt() }
                val index_other = locations.indexOf(parts[1])
        var row_x = Array<Int>(cols + 1) {0}
        row_x[index] = 1
        row_x[index_other] = -1
        row_x[cols] = coords[0]
        matrix.add(row_x)
        var row_y = Array<Int>(cols + 1) {0}
        row_y[index * 2] = 1
        row_y[index_other * 2] = -1
        row_y[cols] = coords[1]
        matrix.add(row_y)
        }
    }

    for (i in lines) {
        matchInstruction(i)
    }

    val eliminated = gaussianElimination(matrix)
    println(eliminated)
}

if (args[0] == "one") {
    partOne()
} else if (args[0] == "two") {
    partTwo()
}
