program aoc_day_4
   implicit none
   integer :: comparison_counter = 0
   character(len=3) :: arg
   call GET_COMMAND_ARGUMENT(1, arg)
   if (arg == "one") then
      call part_one
   end if
   if (arg == "two") then
      call part_two
   end if

contains
   subroutine part_one
      implicit none
      character(len=8) :: input = "_"
      integer :: ios
      integer :: count = 0

      do
         read (*, *, iostat=ios) input
         if (ios /= 0) exit
         call barcode_instructions(input, count)
      end do
      print *, count

   end subroutine part_one

   subroutine part_two
      use iso_fortran_env, only: iostat_end, iostat_eor
      implicit none
      character(:), allocatable :: input
      character :: ch
      integer :: ios
      integer :: count = 0

      input = ""
      do
         read (*, '(A)', advance='no', iostat=ios) ch

         if (ios == iostat_end) exit
         if (ios == iostat_eor) cycle
         if (ios /= 0) exit

         if (ch == ' ' .or. ch == achar(9)) cycle
         input = input//ch
      end do

      call barcode_instructions(input, count)

      print *, count
   end subroutine part_two

   subroutine barcode_instructions(input, count)
      implicit none
      character(len=*), intent(in) :: input
      integer, intent(out) :: count
      integer, dimension(2056) :: instructions
      integer :: i, j, char, prev, instr, length
      logical :: complete

      length = len(input)
      ! print *, input
      ! print *, length

      do i = 1, length
         complete = .True.
         instructions = 0
         do j = 1, length
            prev = mod((j - 1), i) + 1
            char = ichar(input(j:j))
            instr = instructions(prev)
            ! print "(5(A6,I3))", "i:", i, "j:", j, " chr:", char, "prv:", prev, "ins:", instr

            if (char > 32) then
               if (instr == 0 .or. instr == 63) then
                  instructions(prev) = char
               else if (instr /= char .and. char /= 63) then
                  complete = .False.
                  exit
               end if
            else
               exit
            end if
         end do
         if (complete) then
            count = i + count
            return
         end if
      end do
   end subroutine barcode_instructions
end program aoc_day_4
