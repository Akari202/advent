(defparameter part (read-from-string  (cadr *posix-argv*)))
(defparameter seed (subseq (read-line *standard-input* nil nil) 6))
(defparameter seed_length (length seed))
(defparameter start_index (parse-integer (subseq (read-line *standard-input* nil nil) 16)))
(defparameter run_length (parse-integer (subseq (read-line *standard-input* nil nil) 17)))

(defun get_lower (index)
  (let (
        (n (ceiling (+ -0.5 (sqrt (* -1 (- (expt 0.5 2) (* 2 (- index seed_length)))))))))
       (+ seed_length (/ (* n (+ 1 n)) 2) n (- index))))

(defun get_seed (index)
  (let
   ((seed_index index))
   (loop
     (setq seed_index (get_lower seed_index))
     (when (<= seed_index seed_length) (return seed_index)))))

(defun get_password (start_index run_length seed)
  (coerce
   (loop for i from start_index
         below (+ start_index run_length)
         collect (char seed (- (get_seed i) 1)))
   'string))

(if (string= part "ONE") (print (get_password start_index run_length seed)))
; Wow doing part one correctly really paid off
; feeling like a genius right now tbh
(if (string= part "TWO") (print (get_password (+ start_index 100000000000000) run_length seed)))

