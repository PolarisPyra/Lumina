=== FUN_140022a30 140022a30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_140022a30(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  double dVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  int iVar12;
  undefined1 *puVar13;
  char cVar14;
  longlong *plVar15;
  longlong lVar16;
  int iVar17;
  longlong *plVar18;
  longlong *plVar19;
  double dVar20;
  double dVar21;
  undefined1 auStack_118 [32];
  int local_f8;
  longlong local_f0;
  int local_e8;
  undefined1 *local_e0;
  int *local_d8;
  longlong *local_d0;
  undefined1 local_c8 [16];
  ulonglong local_b8;
  
  dVar11 = DAT_140398718;
  dVar10 = DAT_1403986e0;
  dVar9 = DAT_1403986c8;
  dVar8 = DAT_1403986b0;
  dVar7 = DAT_140398698;
  dVar20 = DAT_140398678;
  local_b8 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  local_d0 = (longlong *)(param_1 + 0x20);
  if (param_6 == (longlong *)0x0) {
    plVar15 = (longlong *)(*(longlong *)(*local_d0 + 0x180) + 0x328);
  }
  else {
    plVar15 = param_6;
  }
  lVar16 = plVar15[1];
  local_e8 = param_4;
  local_e0 = param_3;
  local_d8 = param_2;
  do {
    plVar15 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar15 = (longlong *)(*(longlong *)(*local_d0 + 0x180) + 0x328);
    }
    if (lVar16 == *plVar15) {
      return 0;
    }
    if (*(longlong *)(lVar16 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar16 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    lVar4 = *(longlong *)*(undefined1 (*) [16])(lVar16 + -0x10);
    plVar15 = *(longlong **)(lVar16 + -8);
    local_c8 = *(undefined1 (*) [16])(lVar16 + -0x10);
    if ((*(int *)(lVar4 + 0x24) != 9) || (*(int *)(lVar4 + 0x28) != 1)) {
      local_f0 = lVar4 + 0x58;
      local_f8 = param_5;
      cVar14 = FUN_140022a30(param_1,local_d8,param_3,local_e8);
      if (cVar14 != '\0') goto LAB_1400230da;
    }
    if ((*(int *)(lVar4 + 0x24) == 9) && (*(int *)(lVar4 + 0x28) == 1)) {
      iVar17 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
      if ((iVar17 < *(int *)(lVar4 + 0x4c)) ||
         (lVar5 = *(longlong *)(*(longlong *)(lVar4 + 0x60) + -0x10),
         *(int *)(lVar5 + 0x4c) < iVar17)) goto LAB_140022e47;
      if (*(int *)(lVar4 + 0x4c) == iVar17) {
        iVar17 = *(int *)(param_1 + 0x2d4);
        if (iVar17 < 1) {
          dVar21 = dVar20;
        }
        else if (iVar17 == 1) {
          dVar21 = dVar7;
        }
        else if (iVar17 == 2) {
          dVar21 = dVar8;
        }
        else if (iVar17 == 3) {
          dVar21 = dVar9;
        }
        else {
          dVar21 = dVar10;
        }
        dVar21 = ((double)((float)*(int *)(param_1 + 0x2d0) + (float)*(int *)(lVar4 + 0x40)) *
                 dVar21) / dVar11;
        dVar21 = (double)FUN_1402a8ee4(lVar5,(dVar20 - dVar21) * (double)local_d8[3] +
                                             (double)local_d8[1] * dVar21);
        iVar17 = (int)dVar21;
        if (((((float)*(int *)(lVar4 + 0x38) <= *(float *)(param_3 + 0x10)) &&
             (*(float *)(param_3 + 0x10) <= (float)(*(int *)(lVar4 + 0x38) + *(int *)(lVar4 + 0x3c))
             )) && (iVar17 + -4 <= param_5)) && (param_5 <= iVar17 + 4)) {
          *param_3 = 1;
          if (plVar15 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar15 + 1) = (int)plVar15[1] + 1;
            UNLOCK();
          }
          *(longlong *)(param_3 + 0x50) = lVar4;
          plVar18 = *(longlong **)(param_3 + 0x58);
          *(longlong **)(param_3 + 0x58) = plVar15;
          if (plVar18 != (longlong *)0x0) {
            LOCK();
            plVar19 = plVar18 + 1;
            lVar16 = *plVar19;
            *(int *)plVar19 = (int)*plVar19 + -1;
            UNLOCK();
            if ((int)lVar16 == 1) {
              (**(code **)*plVar18)(plVar18);
              LOCK();
              piVar1 = (int *)((longlong)plVar18 + 0xc);
              iVar3 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar18 + 8))(plVar18);
              }
            }
          }
          iVar12 = local_e8;
          *(undefined4 *)(param_3 + 0x48) = 9;
          iVar3 = *(int *)(lVar4 + 0x38);
          *(float *)(param_3 + 0x38) =
               ((((float)local_e8 - (float)*local_d8) / ((float)local_d8[2] - (float)*local_d8)) *
                DAT_140398780 - (float)iVar3) /
               ((float)(*(int *)(lVar4 + 0x3c) + iVar3) - (float)iVar3);
          dVar20 = (double)FUN_1402a8ee4(iVar3,local_d8,(double)*local_d8,
                                         (double)((float)*(int *)(lVar4 + 0x38) * DAT_1403985ec));
          *(int *)(param_3 + 0x40) = iVar12 - (int)dVar20;
          *(int *)(param_3 + 0x44) = param_5 - iVar17;
LAB_1400230da:
          if (plVar15 != (longlong *)0x0) {
            LOCK();
            plVar18 = plVar15 + 1;
            lVar16 = *plVar18;
            *(int *)plVar18 = (int)*plVar18 + -1;
            UNLOCK();
            if ((int)lVar16 == 1) {
              (**(code **)*plVar15)(plVar15);
              LOCK();
              piVar1 = (int *)((longlong)plVar15 + 0xc);
              iVar17 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar17 == 1) {
                (**(code **)(*plVar15 + 8))(plVar15);
              }
            }
          }
          return 1;
        }
      }
      plVar18 = *(longlong **)(lVar4 + 0x58);
      plVar19 = *(longlong **)(lVar4 + 0x60);
      local_c8._0_8_ = plVar19;
      if (plVar18 != plVar19) {
        do {
          if (plVar18[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar18[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar4 = *plVar18;
          plVar6 = (longlong *)plVar18[1];
          iVar17 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
          if (*(int *)(lVar4 + 0x4c) == iVar17) {
            iVar3 = *(int *)(param_1 + 0x2d4);
            if (iVar3 < 1) {
              dVar21 = dVar20;
            }
            else if (iVar3 == 1) {
              dVar21 = dVar7;
            }
            else if (iVar3 == 2) {
              dVar21 = dVar8;
            }
            else if (iVar3 == 3) {
              dVar21 = dVar9;
            }
            else {
              dVar21 = dVar10;
            }
            dVar21 = ((double)((float)*(int *)(param_1 + 0x2d0) + (float)*(int *)(lVar4 + 0x40)) *
                     dVar21) / dVar11;
            dVar21 = (double)FUN_1402a8ee4(iVar17,(dVar20 - dVar21) * (double)local_d8[3] +
                                                  (double)local_d8[1] * dVar21);
            puVar13 = local_e0;
            iVar17 = (int)dVar21;
            if ((((float)*(int *)(lVar4 + 0x38) <= *(float *)(local_e0 + 0x10)) &&
                (*(float *)(local_e0 + 0x10) <=
                 (float)(*(int *)(lVar4 + 0x3c) + *(int *)(lVar4 + 0x38)))) &&
               ((iVar17 + -4 <= param_5 && (param_5 <= iVar17 + 4)))) {
              *local_e0 = 1;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                UNLOCK();
              }
              *(longlong *)(local_e0 + 0x50) = lVar4;
              plVar18 = *(longlong **)(local_e0 + 0x58);
              *(longlong **)(local_e0 + 0x58) = plVar6;
              if (plVar18 != (longlong *)0x0) {
                LOCK();
                plVar19 = plVar18 + 1;
                lVar16 = *plVar19;
                *(int *)plVar19 = (int)*plVar19 + -1;
                UNLOCK();
                if ((int)lVar16 == 1) {
                  (**(code **)*plVar18)(plVar18);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar18 + 0xc);
                  iVar3 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar3 == 1) {
                    (**(code **)(*plVar18 + 8))(plVar18);
                  }
                }
              }
              iVar12 = local_e8;
              *(undefined4 *)(puVar13 + 0x48) = 9;
              iVar3 = *(int *)(lVar4 + 0x38);
              *(float *)(puVar13 + 0x38) =
                   ((((float)local_e8 - (float)*local_d8) / ((float)local_d8[2] - (float)*local_d8))
                    * DAT_140398780 - (float)iVar3) /
                   ((float)(*(int *)(lVar4 + 0x3c) + iVar3) - (float)iVar3);
              dVar20 = (double)((float)*(int *)(lVar4 + 0x38) * DAT_1403985ec);
              dVar20 = (double)FUN_1402a8ee4(iVar3,local_d8,dVar20,(double)local_d8[2] * dVar20);
              *(int *)(puVar13 + 0x40) = iVar12 - (int)dVar20;
              *(int *)(puVar13 + 0x44) = param_5 - iVar17;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                plVar18 = plVar6 + 1;
                lVar16 = *plVar18;
                *(int *)plVar18 = (int)*plVar18 + -1;
                UNLOCK();
                if ((int)lVar16 == 1) {
                  (**(code **)*plVar6)(plVar6);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar6 + 0xc);
                  iVar17 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar17 == 1) {
                    (**(code **)(*plVar6 + 8))(plVar6);
                  }
                }
              }
              goto LAB_1400230da;
            }
            plVar19 = (longlong *)local_c8._0_8_;
          }
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar6 + 1;
            lVar4 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar6)(plVar6);
              LOCK();
              piVar1 = (int *)((longlong)plVar6 + 0xc);
              iVar17 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar17 == 1) {
                (**(code **)(*plVar6 + 8))(plVar6);
              }
            }
          }
          plVar18 = plVar18 + 2;
        } while (plVar18 != plVar19);
      }
      if (plVar15 != (longlong *)0x0) {
        LOCK();
        plVar18 = plVar15 + 1;
        lVar4 = *plVar18;
        *(int *)plVar18 = (int)*plVar18 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar15)(plVar15);
          LOCK();
          piVar1 = (int *)((longlong)plVar15 + 0xc);
          iVar17 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar17 == 1) {
            (**(code **)(*plVar15 + 8))(plVar15);
          }
        }
      }
      param_3 = local_e0;
    }
    else {
LAB_140022e47:
      if (plVar15 != (longlong *)0x0) {
        LOCK();
        plVar18 = plVar15 + 1;
        lVar4 = *plVar18;
        *(int *)plVar18 = (int)*plVar18 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar15)(plVar15);
          LOCK();
          piVar1 = (int *)((longlong)plVar15 + 0xc);
          iVar17 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar17 == 1) {
            (**(code **)(*plVar15 + 8))(plVar15);
          }
        }
      }
    }
    lVar16 = lVar16 + -0x10;
  } while( true );
}


=== FUN_140023160 140023160

undefined8 FUN_140023160(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong *plVar6;
  float fVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  double dVar12;
  int iVar13;
  longlong lVar14;
  longlong lVar15;
  int iVar16;
  longlong *plVar17;
  double dVar18;
  double dVar19;
  
  dVar12 = DAT_140398718;
  dVar11 = DAT_1403986e0;
  dVar10 = DAT_1403986c8;
  dVar9 = DAT_1403986b0;
  dVar8 = DAT_140398698;
  dVar18 = DAT_140398678;
  lVar15 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  lVar14 = *(longlong *)(lVar15 + 0x330);
  if (lVar14 != *(longlong *)(lVar15 + 0x328)) {
    do {
      lVar15 = lVar14 + -0x10;
      if (*(longlong *)(lVar14 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar14 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar3 = *(longlong *)(lVar14 + -0x10);
      plVar4 = *(longlong **)(lVar14 + -8);
      if ((*(int *)(lVar3 + 0x24) == 10) && (*(int *)(lVar3 + 0x28) == 1)) {
        iVar16 = *(int *)(*(longlong *)(param_1 + 8) + 0x28);
        if ((iVar16 < *(int *)(lVar3 + 0x4c)) ||
           (*(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c) < iVar16))
        goto LAB_14002351b;
        if (*(int *)(lVar3 + 0x4c) == iVar16) {
          iVar16 = *(int *)(param_1 + 0x2d4);
          if (iVar16 < 1) {
            dVar19 = dVar18;
          }
          else if (iVar16 == 1) {
            dVar19 = dVar8;
          }
          else if (iVar16 == 2) {
            dVar19 = dVar9;
          }
          else if (iVar16 == 3) {
            dVar19 = dVar10;
          }
          else {
            dVar19 = dVar11;
          }
          dVar19 = ((double)((float)*(int *)(param_1 + 0x2d0) + (float)*(int *)(lVar3 + 0x40)) *
                   dVar19) / dVar12;
          dVar19 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar18 - dVar19) +
                                         (double)param_2[1] * dVar19);
          iVar16 = (int)dVar19;
          if (((((float)*(int *)(lVar3 + 0x38) <= *(float *)(param_3 + 0x10)) &&
               (*(float *)(param_3 + 0x10) <=
                (float)(*(int *)(lVar3 + 0x3c) + *(int *)(lVar3 + 0x38)))) &&
              (iVar16 + -4 <= param_5)) && (param_5 <= iVar16 + 4)) {
            *param_3 = 1;
            if (plVar4 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar4 + 1) = (int)plVar4[1] + 1;
              UNLOCK();
            }
            plVar5 = *(longlong **)(param_3 + 0x58);
            *(longlong *)(param_3 + 0x50) = lVar3;
            *(longlong **)(param_3 + 0x58) = plVar4;
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              plVar17 = plVar5 + 1;
              lVar15 = *plVar17;
              *(int *)plVar17 = (int)*plVar17 + -1;
              UNLOCK();
              if ((int)lVar15 == 1) {
                (**(code **)*plVar5)(plVar5);
                LOCK();
                piVar1 = (int *)((longlong)plVar5 + 0xc);
                iVar13 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar13 == 1) {
                  (**(code **)(*plVar5 + 8))(plVar5);
                }
              }
            }
            *(undefined4 *)(param_3 + 0x48) = 9;
            iVar13 = *(int *)(lVar3 + 0x38);
            *(float *)(param_3 + 0x38) =
                 ((((float)param_4 - (float)*param_2) / ((float)param_2[2] - (float)*param_2)) *
                  DAT_140398780 - (float)iVar13) /
                 ((float)(*(int *)(lVar3 + 0x3c) + iVar13) - (float)iVar13);
            dVar18 = (double)FUN_1402a8ee4(iVar13,(double)param_2[2] *
                                                  (double)((float)*(int *)(lVar3 + 0x38) *
                                                          DAT_1403985ec));
            *(int *)(param_3 + 0x40) = param_4 - (int)dVar18;
            *(int *)(param_3 + 0x44) = param_5 - iVar16;
LAB_1400237b2:
            if (plVar4 != (longlong *)0x0) {
              LOCK();
              plVar5 = plVar4 + 1;
              lVar15 = *plVar5;
              *(int *)plVar5 = (int)*plVar5 + -1;
              UNLOCK();
              if ((int)lVar15 == 1) {
                (**(code **)*plVar4)(plVar4);
                LOCK();
                piVar1 = (int *)((longlong)plVar4 + 0xc);
                iVar16 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar16 == 1) {
                  (**(code **)(*plVar4 + 8))(plVar4);
                }
              }
            }
            return 1;
          }
        }
        plVar5 = *(longlong **)(lVar3 + 0x60);
        for (plVar17 = *(longlong **)(lVar3 + 0x58); plVar17 != plVar5; plVar17 = plVar17 + 2) {
          if (plVar17[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar17[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar14 = *plVar17;
          plVar6 = (longlong *)plVar17[1];
          if ((*(int *)(lVar14 + 0x28) != 2) &&
             (*(int *)(lVar14 + 0x4c) == *(int *)(*(longlong *)(param_1 + 8) + 0x28))) {
            iVar16 = *(int *)(param_1 + 0x2d4);
            if (iVar16 < 1) {
              dVar19 = dVar18;
            }
            else if (iVar16 == 1) {
              dVar19 = dVar8;
            }
            else if (iVar16 == 2) {
              dVar19 = dVar9;
            }
            else if (iVar16 == 3) {
              dVar19 = dVar10;
            }
            else {
              dVar19 = dVar11;
            }
            dVar19 = ((double)((float)*(int *)(param_1 + 0x2d0) + (float)*(int *)(lVar14 + 0x40)) *
                     dVar19) / dVar12;
            dVar19 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar18 - dVar19) +
                                           (double)param_2[1] * dVar19);
            iVar16 = (int)dVar19;
            if ((((float)*(int *)(lVar14 + 0x38) <= *(float *)(param_3 + 0x10)) &&
                (*(float *)(param_3 + 0x10) <=
                 (float)(*(int *)(lVar14 + 0x38) + *(int *)(lVar14 + 0x3c)))) &&
               ((iVar16 + -4 <= param_5 && (param_5 <= iVar16 + 4)))) {
              *param_3 = 1;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                UNLOCK();
              }
              plVar5 = *(longlong **)(param_3 + 0x58);
              *(longlong *)(param_3 + 0x50) = lVar14;
              *(longlong **)(param_3 + 0x58) = plVar6;
              if (plVar5 != (longlong *)0x0) {
                LOCK();
                plVar17 = plVar5 + 1;
                lVar15 = *plVar17;
                *(int *)plVar17 = (int)*plVar17 + -1;
                UNLOCK();
                if ((int)lVar15 == 1) {
                  (**(code **)*plVar5)(plVar5);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar5 + 0xc);
                  iVar13 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar13 == 1) {
                    (**(code **)(*plVar5 + 8))(plVar5);
                  }
                }
              }
              *(undefined4 *)(param_3 + 0x48) = 9;
              iVar13 = *(int *)(lVar14 + 0x38) + *(int *)(lVar14 + 0x3c);
              fVar7 = (float)*(int *)(lVar14 + 0x38);
              *(float *)(param_3 + 0x38) =
                   ((((float)param_4 - (float)*param_2) / ((float)param_2[2] - (float)*param_2)) *
                    DAT_140398780 - fVar7) / ((float)iVar13 - fVar7);
              dVar18 = (double)FUN_1402a8ee4(iVar13,(double)*param_2,
                                             (double)param_2[2] *
                                             (double)((float)*(int *)(lVar14 + 0x38) * DAT_1403985ec
                                                     ));
              *(int *)(param_3 + 0x44) = param_5 - iVar16;
              *(int *)(param_3 + 0x40) = param_4 - (int)dVar18;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                plVar5 = plVar6 + 1;
                lVar15 = *plVar5;
                *(int *)plVar5 = (int)*plVar5 + -1;
                UNLOCK();
                if ((int)lVar15 == 1) {
                  (**(code **)*plVar6)(plVar6);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar6 + 0xc);
                  iVar16 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar16 == 1) {
                    (**(code **)(*plVar6 + 8))(plVar6);
                  }
                }
              }
              goto LAB_1400237b2;
            }
          }
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar6 + 1;
            lVar14 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar14 == 1) {
              (**(code **)*plVar6)(plVar6);
              LOCK();
              piVar1 = (int *)((longlong)plVar6 + 0xc);
              iVar16 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar16 == 1) {
                (**(code **)(*plVar6 + 8))(plVar6);
              }
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar5 = plVar4 + 1;
          lVar14 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar16 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar16 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
      else {
LAB_14002351b:
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar5 = plVar4 + 1;
          lVar14 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar16 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar16 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
      lVar14 = lVar15;
    } while (lVar15 != *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328));
  }
  return 0;
}


